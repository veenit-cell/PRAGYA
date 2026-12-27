use axum::{extract::State, http::StatusCode, Json};
use chrono::{DateTime, Utc};
use serde::Serialize;

use crate::AppState;

#[derive(Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
    pub service: &'static str,
    pub version: &'static str,
    pub database: &'static str,
    pub timestamp_utc: DateTime<Utc>,
}

/// Health check endpoint.
/// Reports `database: "not_configured"` when started without DATABASE_URL,
/// `database: "connected"` when Postgres responds to `SELECT 1`, or 503 if unreachable.
pub async fn health_check(State(state): State<AppState>) -> (StatusCode, Json<HealthResponse>) {
    let (status_code, status_label, db_label) = match &state.db {
        None => (StatusCode::OK, "ok", "not_configured"),
        Some(pool) => match sqlx::query_scalar::<_, i32>("SELECT 1")
            .fetch_one(pool)
            .await
        {
            Ok(_) => (StatusCode::OK, "ok", "connected"),
            Err(_) => (StatusCode::SERVICE_UNAVAILABLE, "degraded", "unavailable"),
        },
    };

    (
        status_code,
        Json(HealthResponse {
            status: status_label,
            service: "pragya-api",
            version: env!("CARGO_PKG_VERSION"),
            database: db_label,
            timestamp_utc: Utc::now(),
        }),
    )
}

/// Database readiness requires a configured database and the Phase 1 schema.
pub async fn readiness_check(State(state): State<AppState>) -> (StatusCode, Json<HealthResponse>) {
    let database = match &state.db {
        None => "not_configured",
        Some(pool) => match sqlx::query_scalar::<_, bool>(
            "SELECT to_regclass('public.leads') IS NOT NULL
                AND to_regclass('public.student_pii') IS NOT NULL
                AND to_regclass('public.audit_events') IS NOT NULL",
        )
        .fetch_one(pool)
        .await
        {
            Ok(true) => "connected",
            Ok(false) => "schema_missing",
            Err(_) => "unavailable",
        },
    };
    let ready = database == "connected";
    (
        if ready { StatusCode::OK } else { StatusCode::SERVICE_UNAVAILABLE },
        Json(HealthResponse {
            status: if ready { "ready" } else { "not_ready" },
            service: "pragya-api",
            version: env!("CARGO_PKG_VERSION"),
            database,
            timestamp_utc: Utc::now(),
        }),
    )
}
