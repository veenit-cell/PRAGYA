use std::{env, net::SocketAddr, sync::Arc};

use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;
use tracing::{info, warn};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

use pragya_api::{
    build_router,
    config::AppConfig,
    crm::{mem_store::MemCrmStore, pg_store::PgCrmStore, seed::seed_postgres, store::CrmRepository},
    vault::VaultCrypto,
    AppState,
};

#[tokio::main]
async fn main() {
    let _ = dotenvy::dotenv();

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
            Err(err) => {
                warn!("Failed to configure PostgreSQL CRM pool: {err}");
                None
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
        .and_then(|url| PgPoolOptions::new().max_connections(5).connect_lazy(&url).ok());

    if env::args().any(|a| a == "--seed") {
        let Some(pool) = db.as_ref() else {
            eprintln!("--seed requires DATABASE_URL to be configured");
            std::process::exit(1);
        };
        if let Err(err) = seed_postgres(pool, &vault_crypto).await {
            eprintln!("Deterministic seed failed: {err}");
            std::process::exit(1);
        }
        info!("Deterministic synthetic seed completed");
        return;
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
