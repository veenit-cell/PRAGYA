use std::{env, net::SocketAddr, sync::Arc};

use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;
use tracing::{info, warn};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

use pragya_api::{
    build_router,
    config::AppConfig,
    crm::{
        mem_store::MemCrmStore,
        pg_store::PgCrmStore,
        scale_seed::{seed_scale_postgres, ScaleManifest},
        seed::{seed_postgres, TENANT_ID},
        store::CrmRepository,
    },
    vault::VaultCrypto,
    AppState,
};

#[tokio::main]
async fn main() {
    let _ = dotenvy::dotenv();

    if env::args().nth(1).as_deref() == Some("--migrate") {
        if migrate().await.is_err() {
            eprintln!("Migration failed. Check the migration database URL, permissions, and migration files.");
            std::process::exit(1);
        }
        println!("Database migrations applied");
        return;
    }

    let command = env::args().nth(1);
    if matches!(
        command.as_deref(),
        Some("--seed" | "--seed-demo" | "--seed-scale")
    ) {
        let scale = command.as_deref() == Some("--seed-scale");
        let demo = command.as_deref() == Some("--seed-demo");
        if scale && env::var("PRAGYA_SYNTHETIC_DATASET").ok().as_deref() != Some("1") {
            eprintln!("--seed-scale requires PRAGYA_SYNTHETIC_DATASET=1");
            std::process::exit(1);
        }
        if demo && env::var("PRAGYA_DATASET_PURPOSE").ok().as_deref() != Some("demo") {
            eprintln!("--seed-demo requires PRAGYA_DATASET_PURPOSE=demo");
            std::process::exit(1);
        }
        match seed(scale, demo).await {
            Ok(Some(manifest)) => println!(
                "{}",
                serde_json::to_string(&manifest).expect("serializable synthetic manifest")
            ),
            Ok(None) => println!("Deterministic synthetic seed completed"),
            Err(message) => {
                eprintln!("Deterministic seed failed: {message}");
                std::process::exit(1);
            }
        }
        return;
    }

    tracing_subscriber::registry()
        .with(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info,pragya_api=debug")),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let cfg = match AppConfig::from_env() {
        Ok(c) => c,
        Err(err) => {
            eprintln!("Configuration error: {err}");
            std::process::exit(1);
        }
    };

    let vault_crypto = VaultCrypto::new(cfg.vault_aead_key, cfg.vault_hmac_key, 1);

    let db = match cfg.database_url.as_deref() {
        Some(url) => match PgPoolOptions::new().max_connections(10).connect_lazy(url) {
            Ok(pool) => {
                info!("Configured lazy PostgreSQL CRM connection pool");
                Some(pool)
            }
            Err(_) => {
                eprintln!("Invalid DATABASE_URL");
                std::process::exit(1);
            }
        },
        None => {
            warn!("DATABASE_URL not set; running with deterministic in-memory synthetic store");
            None
        }
    };

    let vault_db = env::var("VAULT_DATABASE_URL")
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .and_then(|url| {
            PgPoolOptions::new()
                .max_connections(5)
                .connect_lazy(&url)
                .ok()
        });

    if db.is_some() && vault_db.is_none() {
        eprintln!("A valid VAULT_DATABASE_URL is required with DATABASE_URL");
        std::process::exit(1);
    }

    let crm: Arc<dyn CrmRepository> = match db.clone() {
        Some(pool) => Arc::new(PgCrmStore::new(pool, vault_db, vault_crypto)),
        None => Arc::new(MemCrmStore::new_seeded(vault_crypto)),
    };

    let addr: SocketAddr = format!("{}:{}", cfg.host, cfg.port)
        .parse()
        .expect("valid socket address");

    let app = build_router(AppState {
        db,
        crm,
        allow_dev_actor_headers: cfg.allow_dev_actor_headers,
    });
    let listener = TcpListener::bind(addr)
        .await
        .expect("bind TCP listener for PRAGYA API");

    info!("PRAGYA API listening on http://{addr}");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .expect("serve PRAGYA API");
}

async fn seed(scale: bool, demo: bool) -> Result<Option<ScaleManifest>, String> {
    let url = env::var("SEED_DATABASE_URL")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| "--seed requires SEED_DATABASE_URL".to_string())?;
    let (aead_key, hmac_key) = AppConfig::persistent_vault_keys()?;
    let pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&url)
        .await
        .map_err(|_| "could not connect with SEED_DATABASE_URL".to_string())?;
    let database_name: String = sqlx::query_scalar("SELECT current_database()")
        .fetch_one(&pool)
        .await
        .map_err(|_| "could not identify seed database".to_string())?;
    if demo && database_name != "pragya_demo" {
        return Err("--seed-demo requires the separate pragya_demo database".to_string());
    }
    if scale && database_name == "pragya_demo" {
        return Err("--seed-scale cannot target the demo database".to_string());
    }
    if !demo && !scale && database_name == "pragya_demo" {
        return Err("use --seed-demo for the separate demo database".to_string());
    }
    if demo {
        let mut check = pool
            .begin()
            .await
            .map_err(|_| "could not inspect demo database".to_string())?;
        sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
            .bind(TENANT_ID.to_string())
            .execute(&mut *check)
            .await
            .map_err(|_| "could not scope demo database inspection".to_string())?;
        let (leads, devices, interactions, audit_events): (i64, i64, i64, i64) = sqlx::query_as(
            "SELECT (SELECT count(*) FROM leads), (SELECT count(*) FROM devices),
                        (SELECT count(*) FROM interactions), (SELECT count(*) FROM audit_events)",
        )
        .fetch_one(&mut *check)
        .await
        .map_err(|_| "demo database requires applied migrations".to_string())?;
        check
            .rollback()
            .await
            .map_err(|_| "could not close demo inspection".to_string())?;
        if !demo_counts_allowed(leads, devices, interactions, audit_events) {
            return Err(
                "--seed-demo requires an empty or existing 12-lead demo database".to_string(),
            );
        }
    }
    let vault = VaultCrypto::new(aead_key, hmac_key, 1);
    if scale {
        let random_seed = env::var("PRAGYA_SYNTHETIC_SEED")
            .map_err(|_| "--seed-scale requires PRAGYA_SYNTHETIC_SEED".to_string())?
            .parse::<u64>()
            .map_err(|_| "PRAGYA_SYNTHETIC_SEED must be an unsigned integer".to_string())?;
        seed_scale_postgres(&pool, &vault, random_seed)
            .await
            .map(Some)
            .map_err(|error| format!("synthetic scale database error: {error}"))
    } else {
        seed_postgres(&pool, &vault)
            .await
            .map(|_| None)
            .map_err(|_| {
                "check that migrations are applied and the seed role has write access".to_string()
            })
    }
}

fn demo_counts_allowed(leads: i64, devices: i64, interactions: i64, audit_events: i64) -> bool {
    matches!(leads, 0 | 12) && devices == 0 && interactions == 0 && audit_events == 0
}

#[cfg(test)]
mod demo_seed_tests {
    use super::demo_counts_allowed;

    #[test]
    fn demo_database_accepts_only_empty_or_small_fixture() {
        assert!(demo_counts_allowed(0, 0, 0, 0));
        assert!(demo_counts_allowed(12, 0, 0, 0));
        assert!(!demo_counts_allowed(1000, 0, 0, 0));
        assert!(!demo_counts_allowed(12, 1, 0, 0));
        assert!(!demo_counts_allowed(12, 0, 2000, 10000));
    }
}

async fn migrate() -> Result<(), Box<dyn std::error::Error>> {
    let url = env::var("MIGRATION_DATABASE_URL")?;
    let directory = env::var("MIGRATIONS_DIR").unwrap_or_else(|_| "../migrations".into());
    let pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&url)
        .await?;
    let migrations = sqlx::migrate::Migrator::new(std::path::Path::new(&directory)).await?;
    migrations.run(&pool).await?;
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sig) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            sig.recv().await;
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
