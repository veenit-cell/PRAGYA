use std::{env, sync::Arc};

use sqlx::postgres::PgPoolOptions;
use tower::ServiceBuilder;
use tracing::info;
use vercel_runtime::{axum::VercelLayer, Error};

use pragya_api::{
    build_router,
    config::AppConfig,
    crm::{mem_store::MemCrmStore, pg_store::PgCrmStore, seed::seed_postgres, store::CrmRepository},
    vault::VaultCrypto,
    AppState,
};

#[tokio::main]
async fn main() -> Result<(), Error> {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info,pragya_api=debug")),
        )
        .try_init();

    let cfg = AppConfig::from_env().map_err(Error::from)?;
    let vault_crypto = VaultCrypto::new(cfg.vault_aead_key, cfg.vault_hmac_key, 1);

    // Prefer unpooled URL for migrations if available, else DATABASE_URL.
    let migration_url = env::var("DATABASE_URL_UNPOOLED")
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .or_else(|| cfg.database_url.clone());

    let db = match cfg.database_url.as_deref() {
        Some(url) => {
            let pool = PgPoolOptions::new()
                .max_connections(5)
                .connect_lazy(url)
                .map_err(|e| Error::from(format!("Invalid DATABASE_URL: {e}")))?;
            Some(pool)
        }
        None => None,
    };

    if let Some(ref mig_url) = migration_url {
        let mig_pool = PgPoolOptions::new()
            .max_connections(2)
            .connect(mig_url)
            .await
            .map_err(|e| Error::from(format!("Migration DB connect failed: {e}")))?;
        sqlx::migrate!("./migrations")
            .run(&mig_pool)
            .await
            .map_err(|e| Error::from(format!("Migrations failed: {e}")))?;
        seed_postgres(&mig_pool, &vault_crypto)
            .await
            .map_err(|e| Error::from(format!("Seed failed: {e}")))?;
        info!("Vercel cold-start migrations and synthetic seed verified");
    }

    let vault_db = env::var("VAULT_DATABASE_URL")
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .and_then(|url| PgPoolOptions::new().max_connections(5).connect_lazy(&url).ok());

    if db.is_some() && vault_db.is_none() {
        return Err(Error::from("A valid VAULT_DATABASE_URL is required with DATABASE_URL"));
    }

    let audit_db = env::var("AUDIT_DATABASE_URL")
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .and_then(|url| PgPoolOptions::new().max_connections(5).connect_lazy(&url).ok());

    let crm: Arc<dyn CrmRepository> = match db.clone() {
        Some(pool) => Arc::new(PgCrmStore::new(pool, vault_db.clone(), vault_crypto)),
        None => Arc::new(MemCrmStore::new_seeded(vault_crypto)),
    };

    let router = build_router(AppState {
        db,
        vault_db,
        audit_db,
        crm,
        allow_dev_actor_headers: cfg.allow_dev_actor_headers,
        session_signing_key: cfg.session_signing_key,
        ml_hmac_key: cfg.ml_hmac_key,
    });

    let app = ServiceBuilder::new()
        .layer(VercelLayer::new())
        .service(router);

    vercel_runtime::run(app).await
}
