use axum::{extract::State, http::StatusCode, Json};
use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::PgPool;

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

/// Readiness requires both CRM schema and a usable separate audit writer.
pub async fn readiness_check(State(state): State<AppState>) -> (StatusCode, Json<HealthResponse>) {
    let crm_database = match &state.db {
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
    let database = if crm_database != "connected" {
        crm_database
    } else if let Some(pool) = &state.vault_db {
        match restricted_vault_role_ready(pool).await {
            Ok(true) => audit_readiness(&state.audit_db).await,
            Ok(false) => "vault_role_not_restricted",
            Err(_) => "vault_unavailable",
        }
    } else {
        "vault_not_configured"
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

async fn audit_readiness(audit_pool: &Option<PgPool>) -> &'static str {
    let Some(pool) = audit_pool else { return "audit_not_configured"; };
    match sqlx::query_scalar::<_, bool>(
        "SELECT current_user = 'pragya_audit_live_20261228'
          AND EXISTS (SELECT 1 FROM pg_roles WHERE rolname = current_user
                      AND NOT rolsuper AND NOT rolbypassrls AND NOT rolcreatedb AND NOT rolcreaterole AND NOT rolinherit)
          AND NOT EXISTS (SELECT 1 FROM pg_auth_members WHERE member = (SELECT oid FROM pg_roles WHERE rolname=current_user))
          AND has_schema_privilege(current_user, 'public', 'USAGE')
          AND EXISTS (SELECT 1 FROM pg_class c JOIN pg_namespace n ON n.oid=c.relnamespace
                      WHERE n.nspname='public' AND c.relname='audit_events' AND c.relrowsecurity AND c.relforcerowsecurity)
          AND EXISTS (SELECT 1 FROM pg_policy p JOIN pg_class c ON c.oid=p.polrelid JOIN pg_namespace n ON n.oid=c.relnamespace
                      WHERE n.nspname='public' AND c.relname='audit_events'
                        AND position('app.current_tenant_id' in pg_get_expr(p.polqual,p.polrelid))>0
                        AND position('app.current_tenant_id' in pg_get_expr(p.polwithcheck,p.polrelid))>0)
          AND EXISTS (SELECT 1 FROM pg_class c JOIN pg_namespace n ON n.oid=c.relnamespace
                      WHERE n.nspname='public' AND c.relname='risk_events' AND c.relrowsecurity AND c.relforcerowsecurity)
          AND EXISTS (SELECT 1 FROM pg_policy p JOIN pg_class c ON c.oid=p.polrelid JOIN pg_namespace n ON n.oid=c.relnamespace
                      WHERE n.nspname='public' AND c.relname='risk_events'
                        AND position('app.current_tenant_id' in pg_get_expr(p.polqual,p.polrelid))>0
                        AND position('app.current_tenant_id' in pg_get_expr(p.polwithcheck,p.polrelid))>0)
          AND NOT EXISTS (SELECT 1 FROM pg_class c JOIN pg_namespace n ON n.oid=c.relnamespace
                          WHERE n.nspname='public' AND c.relname IN ('audit_events','risk_events')
                            AND c.relowner=(SELECT oid FROM pg_roles WHERE rolname=current_user))
          AND has_table_privilege(current_user,'public.audit_events','SELECT')
          AND has_table_privilege(current_user,'public.audit_events','INSERT')
          AND NOT has_table_privilege(current_user,'public.audit_events','UPDATE')
          AND NOT has_table_privilege(current_user,'public.audit_events','DELETE')
          AND NOT has_table_privilege(current_user,'public.audit_events','TRUNCATE')
          AND has_table_privilege(current_user,'public.risk_events','SELECT')
          AND has_column_privilege(current_user,'public.risk_events','id','INSERT')
          AND has_column_privilege(current_user,'public.risk_events','tenant_id','INSERT')
          AND has_column_privilege(current_user,'public.risk_events','session_id','INSERT')
          AND has_column_privilege(current_user,'public.risk_events','score','INSERT')
          AND has_column_privilege(current_user,'public.risk_events','model_version','INSERT')
          AND has_column_privilege(current_user,'public.risk_events','explanation','INSERT')
          AND has_column_privilege(current_user,'public.risk_events','disposition','INSERT')
          AND NOT has_table_privilege(current_user,'public.risk_events','INSERT')
          AND has_column_privilege(current_user,'public.risk_events','disposition','UPDATE')
          AND has_column_privilege(current_user,'public.risk_events','reviewed_by','UPDATE')
          AND has_column_privilege(current_user,'public.risk_events','reviewed_at','UPDATE')
          AND NOT has_table_privilege(current_user,'public.risk_events','UPDATE')
          AND NOT has_table_privilege(current_user,'public.risk_events','DELETE')
          AND NOT has_table_privilege(current_user,'public.risk_events','TRUNCATE')
          AND has_column_privilege(current_user,'public.risk_events','event_key','INSERT')
          AND has_column_privilege(current_user,'public.tenants','id','SELECT')
          AND has_column_privilege(current_user,'public.users','id','SELECT')
          AND has_column_privilege(current_user,'public.users','tenant_id','SELECT')
          AND has_column_privilege(current_user,'public.users','role','SELECT')
          AND has_column_privilege(current_user,'public.sessions','id','SELECT')
          AND has_column_privilege(current_user,'public.sessions','tenant_id','SELECT')
          AND has_column_privilege(current_user,'public.sessions','user_id','SELECT')
          AND has_column_privilege(current_user,'public.sessions','expiry','SELECT')
          AND has_column_privilege(current_user,'public.sessions','revoked_at','SELECT')
          AND has_table_privilege(current_user,'public.session_telemetry_windows','SELECT')
          AND has_column_privilege(current_user,'public.session_telemetry_windows','published_at','UPDATE')
          AND has_column_privilege(current_user,'public.session_telemetry_windows','published_model_version','UPDATE')
          AND has_column_privilege(current_user,'public.session_telemetry_windows','tenant_id','INSERT')
          AND has_column_privilege(current_user,'public.session_telemetry_windows','session_id','INSERT')
          AND has_column_privilege(current_user,'public.session_telemetry_windows','window_started_at','INSERT')
          AND has_column_privilege(current_user,'public.session_telemetry_windows','window_ended_at','INSERT')
          AND has_column_privilege(current_user,'public.session_telemetry_windows','role','INSERT')
          AND has_column_privilege(current_user,'public.session_telemetry_windows','features','INSERT')
          AND has_column_privilege(current_user,'public.session_telemetry_windows','event_key','INSERT')
          AND has_column_privilege(current_user,'public.session_telemetry_windows','completed_at','INSERT')
          AND NOT has_table_privilege(current_user,'public.session_telemetry_windows','INSERT')
          AND EXISTS (SELECT 1 FROM pg_class c JOIN pg_namespace n ON n.oid=c.relnamespace
                      WHERE n.nspname='public' AND c.relname='session_telemetry_windows'
                        AND c.relrowsecurity AND c.relforcerowsecurity)",
    ).fetch_one(pool).await {
        Ok(true) => "connected",
        Ok(false) => "audit_role_not_restricted",
        Err(_) => "audit_unavailable",
    }
}

async fn restricted_vault_role_ready(pool: &PgPool) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        "SELECT current_user = 'pragya_vault'
          AND EXISTS (SELECT 1 FROM pg_roles WHERE rolname=current_user
                      AND NOT rolsuper AND NOT rolbypassrls AND NOT rolcreatedb AND NOT rolcreaterole AND NOT rolinherit)
          AND NOT EXISTS (SELECT 1 FROM pg_auth_members WHERE member=(SELECT oid FROM pg_roles WHERE rolname=current_user))
          AND has_schema_privilege(current_user,'public','USAGE')
          AND EXISTS (SELECT 1 FROM pg_class c JOIN pg_namespace n ON n.oid=c.relnamespace
                      WHERE n.nspname='public' AND c.relname='student_pii' AND c.relrowsecurity AND c.relforcerowsecurity)
          AND EXISTS (SELECT 1 FROM pg_policy p JOIN pg_class c ON c.oid=p.polrelid JOIN pg_namespace n ON n.oid=c.relnamespace
                      WHERE n.nspname='public' AND c.relname='student_pii'
                        AND position('app.current_tenant_id' in pg_get_expr(p.polqual,p.polrelid))>0
                        AND position('app.current_tenant_id' in pg_get_expr(p.polwithcheck,p.polrelid))>0)
          AND EXISTS (SELECT 1 FROM pg_class c JOIN pg_namespace n ON n.oid=c.relnamespace
                      WHERE n.nspname='public' AND c.relname='leads' AND c.relrowsecurity AND c.relforcerowsecurity)
          AND EXISTS (SELECT 1 FROM pg_policy p JOIN pg_class c ON c.oid=p.polrelid JOIN pg_namespace n ON n.oid=c.relnamespace
                      WHERE n.nspname='public' AND c.relname='leads'
                        AND position('app.current_tenant_id' in pg_get_expr(p.polqual,p.polrelid))>0
                        AND position('app.current_tenant_id' in pg_get_expr(p.polwithcheck,p.polrelid))>0)
          AND NOT EXISTS (SELECT 1 FROM pg_class c JOIN pg_namespace n ON n.oid=c.relnamespace
                          WHERE n.nspname='public' AND c.relname IN ('student_pii','leads')
                            AND c.relowner=(SELECT oid FROM pg_roles WHERE rolname=current_user))
          AND has_table_privilege(current_user,'public.student_pii','SELECT')
          AND has_table_privilege(current_user,'public.student_pii','INSERT')
          AND has_table_privilege(current_user,'public.student_pii','UPDATE')
          AND NOT has_table_privilege(current_user,'public.student_pii','DELETE')
          AND NOT has_table_privilege(current_user,'public.student_pii','TRUNCATE')
          AND has_column_privilege(current_user,'public.leads','id','SELECT')
          AND has_column_privilege(current_user,'public.leads','tenant_id','SELECT')
          AND NOT has_table_privilege(current_user,'public.leads','SELECT')
          AND NOT has_table_privilege(current_user,'public.leads','INSERT')
          AND NOT has_table_privilege(current_user,'public.leads','UPDATE')
          AND NOT has_table_privilege(current_user,'public.leads','DELETE')",
    ).fetch_one(pool).await
}
