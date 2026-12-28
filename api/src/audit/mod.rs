//! Append-only, tenant-scoped record-view audit writer (Phase 3).

use chrono::Utc;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::{error::ApiError, policy::ActorContext};

const EMPTY_CHAIN_HASH: &str = "0000000000000000000000000000000000000000000000000000000000000000";

/// Records one audit event per returned resource before the handler releases its response.
/// In-memory tests have no database and skip persistence; a configured DB without its
/// restricted audit pool fails closed so staff records are never returned unaudited.
pub async fn record_record_views(
    audit_pool: Option<&PgPool>,
    database_configured: bool,
    actor: &ActorContext,
    resource_type: &str,
    resource_ids: &[Uuid],
    pagination_depth: u32,
) -> Result<(), ApiError> {
    if resource_ids.is_empty() {
        return Ok(());
    }
    let Some(pool) = audit_pool else {
        return if database_configured {
            Err(ApiError::DatabaseUnavailable)
        } else {
            Ok(())
        };
    };

    let mut tx = pool.begin().await.map_err(|_| ApiError::DatabaseUnavailable)?;
    set_tenant(&mut tx, actor.tenant_id).await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 20261228))")
        .bind(actor.tenant_id.to_string())
        .execute(&mut *tx)
        .await
        .map_err(|_| ApiError::DatabaseUnavailable)?;

    let previous = sqlx::query_scalar::<_, String>(
        "SELECT event_hash FROM audit_events
         WHERE tenant_id = $1 ORDER BY timestamp DESC, id DESC LIMIT 1",
    )
    .bind(actor.tenant_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|_| ApiError::DatabaseUnavailable)?
    .unwrap_or_else(|| EMPTY_CHAIN_HASH.to_string());

    let mut chain_head = previous;
    let metadata = json!({
        "pagination_depth": pagination_depth.max(1),
        "device_ip_fingerprint": actor.device_ip_fingerprint.as_deref(),
    });
    for resource_id in resource_ids {
        chain_head = insert_event(
            &mut tx,
            actor,
            resource_type,
            Some(*resource_id),
            "view",
            "allow",
            &chain_head,
            &metadata,
        )
        .await?;
    }
    tx.commit().await.map_err(|_| ApiError::DatabaseUnavailable)
}


/// Append a redacted authorization-scope denial for telemetry. The audit event is
/// hash-chained and tenant scoped; no request payload or student data is recorded.
pub async fn record_denied_scope(
    audit_pool: Option<&PgPool>,
    database_configured: bool,
    actor: &ActorContext,
    reason: &'static str,
) -> Result<(), ApiError> {
    let Some(pool) = audit_pool else {
        return if database_configured { Err(ApiError::DatabaseUnavailable) } else { Ok(()) };
    };
    let mut tx = pool.begin().await.map_err(|_| ApiError::DatabaseUnavailable)?;
    set_tenant(&mut tx, actor.tenant_id).await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 20261228))")
        .bind(actor.tenant_id.to_string()).execute(&mut *tx).await
        .map_err(|_| ApiError::DatabaseUnavailable)?;
    let previous = sqlx::query_scalar::<_, String>(
        "SELECT event_hash FROM audit_events WHERE tenant_id = $1 ORDER BY timestamp DESC, id DESC LIMIT 1",
    ).bind(actor.tenant_id).fetch_optional(&mut *tx).await
        .map_err(|_| ApiError::DatabaseUnavailable)?
        .unwrap_or_else(|| EMPTY_CHAIN_HASH.to_string());
    let metadata = json!({ "reason": reason });
    insert_event(&mut tx, actor, "authorization", None, "scope_denied", "deny", &previous, &metadata).await?;
    tx.commit().await.map_err(|_| ApiError::DatabaseUnavailable)
}

/// Enforces a rolling hourly cap of 200 returned lead records per persisted session.
/// A row lock makes concurrent serverless requests consume the same durable budget.
pub async fn reserve_session_read_budget(
    pool: &PgPool,
    actor: &ActorContext,
    count: usize,
) -> Result<(), ApiError> {
    let Some(session_id) = actor.session_id else { return Ok(()); };
    if count == 0 { return Ok(()); }
    let count = i32::try_from(count).map_err(|_| ApiError::ReadBudgetExceeded)?;
    let mut tx = pool.begin().await.map_err(|_| ApiError::DatabaseUnavailable)?;
    set_tenant(&mut tx, actor.tenant_id).await?;
    sqlx::query(
        "INSERT INTO session_read_budgets (tenant_id, session_id) VALUES ($1, $2) ON CONFLICT (session_id) DO NOTHING",
    )
    .bind(actor.tenant_id)
    .bind(session_id)
    .execute(&mut *tx)
    .await
    .map_err(|_| ApiError::DatabaseUnavailable)?;
    let (stored_tenant, used, started): (Uuid, i32, chrono::DateTime<Utc>) = sqlx::query_as(
        "SELECT tenant_id, record_count, window_started_at FROM session_read_budgets WHERE session_id = $1 FOR UPDATE",
    )
    .bind(session_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|_| ApiError::DatabaseUnavailable)?;
    if stored_tenant != actor.tenant_id {
        return Err(ApiError::Unauthorized);
    }
    let elapsed = Utc::now().signed_duration_since(started).num_seconds() >= 3600;
    let next = if elapsed { count } else { used.checked_add(count).ok_or(ApiError::ReadBudgetExceeded)? };
    if next > 200 {
        return Err(ApiError::ReadBudgetExceeded);
    }
    sqlx::query(
        "UPDATE session_read_budgets SET record_count = $1, window_started_at = CASE WHEN $2 THEN now() ELSE window_started_at END WHERE session_id = $3",
    )
    .bind(next)
    .bind(elapsed)
    .bind(session_id)
    .execute(&mut *tx)
    .await
    .map_err(|_| ApiError::DatabaseUnavailable)?;
    tx.commit().await.map_err(|_| ApiError::DatabaseUnavailable)
}

/// Records an aggregate view that has no individual lead resource IDs.
pub async fn record_aggregate_view(
    audit_pool: Option<&PgPool>,
    database_configured: bool,
    actor: &ActorContext,
    resource_type: &str,
) -> Result<(), ApiError> {
    record_record_views(audit_pool, database_configured, actor, resource_type, &[], 1).await?;
    let Some(pool) = audit_pool else {
        return if database_configured {
            Err(ApiError::DatabaseUnavailable)
        } else {
            Ok(())
        };
    };
    let mut tx = pool.begin().await.map_err(|_| ApiError::DatabaseUnavailable)?;
    set_tenant(&mut tx, actor.tenant_id).await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 20261228))")
        .bind(actor.tenant_id.to_string())
        .execute(&mut *tx)
        .await
        .map_err(|_| ApiError::DatabaseUnavailable)?;
    let previous = sqlx::query_scalar::<_, String>(
        "SELECT event_hash FROM audit_events
         WHERE tenant_id = $1 ORDER BY timestamp DESC, id DESC LIMIT 1",
    )
    .bind(actor.tenant_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|_| ApiError::DatabaseUnavailable)?
    .unwrap_or_else(|| EMPTY_CHAIN_HASH.to_string());
    insert_event(
        &mut tx,
        actor,
        resource_type,
        None,
        "aggregate_view",
        "allow",
        &previous,
        &json!({}),
    )
    .await?;
    tx.commit().await.map_err(|_| ApiError::DatabaseUnavailable)
}

pub async fn record_action(
    audit_pool: Option<&PgPool>,
    database_configured: bool,
    actor: &ActorContext,
    resource_type: &str,
    resource_id: Uuid,
    action: &str,
) -> Result<(), ApiError> {
    let Some(pool) = audit_pool else {
        return if database_configured { Err(ApiError::DatabaseUnavailable) } else { Ok(()) };
    };
    let mut tx = pool.begin().await.map_err(|_| ApiError::DatabaseUnavailable)?;
    set_tenant(&mut tx, actor.tenant_id).await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 20261228))")
        .bind(actor.tenant_id.to_string()).execute(&mut *tx).await
        .map_err(|_| ApiError::DatabaseUnavailable)?;
    let previous = sqlx::query_scalar::<_, String>(
        "SELECT event_hash FROM audit_events WHERE tenant_id = $1 ORDER BY timestamp DESC, id DESC LIMIT 1",
    ).bind(actor.tenant_id).fetch_optional(&mut *tx).await
        .map_err(|_| ApiError::DatabaseUnavailable)?
        .unwrap_or_else(|| EMPTY_CHAIN_HASH.to_string());
    insert_event(&mut tx, actor, resource_type, Some(resource_id), action, "allow", &previous, &json!({})).await?;
    tx.commit().await.map_err(|_| ApiError::DatabaseUnavailable)
}

async fn set_tenant(
    tx: &mut Transaction<'_, Postgres>,
    tenant_id: Uuid,
) -> Result<(), ApiError> {
    sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
        .bind(tenant_id.to_string())
        .execute(&mut **tx)
        .await
        .map_err(|_| ApiError::DatabaseUnavailable)?;
    Ok(())
}

async fn insert_event(
    tx: &mut Transaction<'_, Postgres>,
    actor: &ActorContext,
    resource_type: &str,
    resource_id: Option<Uuid>,
    action: &str,
    outcome: &str,
    previous_hash: &str,
    metadata: &Value,
) -> Result<String, ApiError> {
    let id = Uuid::new_v4();
    let timestamp = Utc::now();
    let timestamp_text = timestamp.to_rfc3339_opts(chrono::SecondsFormat::Nanos, true);
    let payload = format!(
        "pragya-audit-v1\n{}\n{}\n{}\n{}\n{}\n{}\n{}",
        actor.tenant_id,
        actor.user_id,
        resource_type,
        resource_id.map(|value| value.to_string()).unwrap_or_default(),
        action,
        outcome,
        timestamp_text,
    );
    let payload = format!("{payload}\n{}", metadata);
    let mut hasher = Sha256::new();
    hasher.update(previous_hash.as_bytes());
    hasher.update(payload.as_bytes());
    let event_hash = hex::encode(hasher.finalize());
    sqlx::query(
        "INSERT INTO audit_events
         (id, tenant_id, session_id, actor_id, resource_type, resource_id, action, outcome, metadata, timestamp, prev_hash, event_hash)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
    )
    .bind(id)
    .bind(actor.tenant_id)
    .bind(actor.session_id)
    .bind(actor.user_id)
    .bind(resource_type)
    .bind(resource_id)
    .bind(action)
    .bind(outcome)
    .bind(metadata)
    .bind(timestamp)
    .bind(previous_hash)
    .bind(&event_hash)
    .execute(&mut **tx)
    .await
    .map_err(|_| ApiError::DatabaseUnavailable)?;
    Ok(event_hash)
}

/// Adds a tamper-evident event to an already-open audit DB transaction. Callers use this for
/// manager dispositions so the change and its audit event commit or roll back together.
pub async fn append_event_in_transaction(
    tx: &mut Transaction<'_, Postgres>,
    actor: &ActorContext,
    resource_type: &str,
    resource_id: Option<Uuid>,
    action: &str,
) -> Result<(), ApiError> {
    set_tenant(tx, actor.tenant_id).await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 20261228))")
        .bind(actor.tenant_id.to_string())
        .execute(&mut **tx)
        .await
        .map_err(|_| ApiError::DatabaseUnavailable)?;
    let previous = sqlx::query_scalar::<_, String>(
        "SELECT event_hash FROM audit_events
         WHERE tenant_id = $1 ORDER BY timestamp DESC, id DESC LIMIT 1",
    )
    .bind(actor.tenant_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(|_| ApiError::DatabaseUnavailable)?
    .unwrap_or_else(|| EMPTY_CHAIN_HASH.to_string());
    insert_event(tx, actor, resource_type, resource_id, action, "allow", &previous, &json!({})).await?;
    Ok(())
}
