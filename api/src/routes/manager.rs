use axum::{
    extract::{Path, Query, State},
    Json,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::{
    audit::append_event_in_transaction,
    error::ApiError,
    policy::{require_manager, validate_pagination, ActorContext},
    AppState,
};

#[derive(Deserialize)]
pub struct PageQuery {
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

#[derive(Serialize, FromRow)]
pub struct AuditEvent {
    pub id: Uuid,
    pub actor_id: Option<Uuid>,
    pub resource_type: String,
    pub resource_id: Option<Uuid>,
    pub action: String,
    pub outcome: String,
    pub timestamp: DateTime<Utc>,
    pub event_hash: String,
}

#[derive(Serialize)]
pub struct AuditListResponse {
    pub items: Vec<AuditEvent>,
    pub limit: u32,
    pub offset: u32,
}

#[derive(Serialize, FromRow)]
pub struct RiskEvent {
    pub id: Uuid,
    pub session_id: Uuid,
    pub score: f64,
    pub model_version: String,
    pub explanation: Value,
    pub disposition: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct RiskListResponse {
    pub items: Vec<RiskEvent>,
    pub limit: u32,
    pub offset: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RiskDispositionRequest {
    pub disposition: RiskDisposition,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RiskDisposition {
    Acknowledged,
    Benign,
    Escalated,
}

impl RiskDisposition {
    fn as_str(self) -> &'static str {
        match self {
            Self::Acknowledged => "acknowledged",
            Self::Benign => "benign",
            Self::Escalated => "escalated",
        }
    }
}

pub async fn list_audit(
    State(state): State<AppState>,
    actor: ActorContext,
    Query(query): Query<PageQuery>,
) -> Result<Json<AuditListResponse>, ApiError> {
    require_manager(&actor)?;
    let (limit, offset) = validate_pagination(query.limit, query.offset)?;
    let pool = required_audit_pool(&state)?;
    let mut tx = pool.begin().await.map_err(|_| ApiError::DatabaseUnavailable)?;
    set_tenant(&mut tx, actor.tenant_id).await?;
    let items = sqlx::query_as::<_, AuditEvent>(
        "SELECT id, actor_id, resource_type, resource_id, action, outcome, timestamp, event_hash
         FROM audit_events WHERE tenant_id = $1
         ORDER BY timestamp DESC, id DESC LIMIT $2 OFFSET $3",
    )
    .bind(actor.tenant_id)
    .bind(limit as i64)
    .bind(offset as i64)
    .fetch_all(&mut *tx)
    .await
    .map_err(|_| ApiError::DatabaseUnavailable)?;
    tx.commit().await.map_err(|_| ApiError::DatabaseUnavailable)?;
    Ok(Json(AuditListResponse { items, limit, offset }))
}

pub async fn list_risk(
    State(state): State<AppState>,
    actor: ActorContext,
    Query(query): Query<PageQuery>,
) -> Result<Json<RiskListResponse>, ApiError> {
    require_manager(&actor)?;
    let (limit, offset) = validate_pagination(query.limit, query.offset)?;
    let pool = required_audit_pool(&state)?;
    // A manager risk-list refresh closes completed UTC telemetry windows for this
    // tenant and publishes their advisory inference through the atomic audit sink.
    let now = Utc::now();
    crate::risk_telemetry::materialize_completed_windows_for_tenant(pool, actor.tenant_id, now).await?;
    crate::risk_telemetry::publish_pending_windows(pool, actor.tenant_id, now).await?;
    let mut tx = pool.begin().await.map_err(|_| ApiError::DatabaseUnavailable)?;
    set_tenant(&mut tx, actor.tenant_id).await?;
    let items = sqlx::query_as::<_, RiskEvent>(
        "SELECT id, session_id, score, model_version, explanation, disposition, created_at
         FROM risk_events WHERE tenant_id = $1
         ORDER BY created_at DESC, id DESC LIMIT $2 OFFSET $3",
    )
    .bind(actor.tenant_id)
    .bind(limit as i64)
    .bind(offset as i64)
    .fetch_all(&mut *tx)
    .await
    .map_err(|_| ApiError::DatabaseUnavailable)?;
    tx.commit().await.map_err(|_| ApiError::DatabaseUnavailable)?;
    Ok(Json(RiskListResponse { items, limit, offset }))
}

pub async fn update_risk_disposition(
    State(state): State<AppState>,
    actor: ActorContext,
    Path(id): Path<Uuid>,
    Json(request): Json<RiskDispositionRequest>,
) -> Result<Json<RiskEvent>, ApiError> {
    require_manager(&actor)?;
    let pool = required_audit_pool(&state)?;
    let mut tx = pool.begin().await.map_err(|_| ApiError::DatabaseUnavailable)?;
    set_tenant(&mut tx, actor.tenant_id).await?;
    let current = sqlx::query_scalar::<_, String>(
        "SELECT disposition FROM risk_events
         WHERE id = $1 AND tenant_id = $2 FOR UPDATE",
    )
    .bind(id)
    .bind(actor.tenant_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|_| ApiError::DatabaseUnavailable)?
    .ok_or(ApiError::NotFound)?;
    if current != "open" {
        return Err(ApiError::Conflict);
    }

    let updated = sqlx::query_as::<_, RiskEvent>(
        "UPDATE risk_events
         SET disposition = $3, reviewed_by = $4, reviewed_at = now()
         WHERE id = $1 AND tenant_id = $2 AND disposition = 'open'
         RETURNING id, session_id, score, model_version, explanation, disposition, created_at",
    )
    .bind(id)
    .bind(actor.tenant_id)
    .bind(request.disposition.as_str())
    .bind(actor.user_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|_| ApiError::DatabaseUnavailable)?
    .ok_or(ApiError::Conflict)?;
    append_event_in_transaction(&mut tx, &actor, "risk_event", Some(id), "disposition").await?;
    tx.commit().await.map_err(|_| ApiError::DatabaseUnavailable)?;
    Ok(Json(updated))
}

fn required_audit_pool(state: &AppState) -> Result<&PgPool, ApiError> {
    state.audit_db.as_ref().ok_or(ApiError::DatabaseUnavailable)
}

async fn set_tenant(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    tenant_id: Uuid,
) -> Result<(), ApiError> {
    sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
        .bind(tenant_id.to_string())
        .execute(&mut **tx)
        .await
        .map_err(|_| ApiError::DatabaseUnavailable)?;
    Ok(())
}
