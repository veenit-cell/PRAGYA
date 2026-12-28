use chrono::{SecondsFormat, Utc};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{error::ApiError, risk_inference::AdvisoryRisk};

/// Persist one risk event and its audit-chain record atomically with the restricted
/// `pragya_audit_live_20261228` pool. `false` means an identical window/model was already recorded.
pub async fn insert_risk_and_audit_once(
    pool: &PgPool,
    event: &AdvisoryRisk,
) -> Result<bool, ApiError> {
    if !event.score.is_finite()
        || !(0.0..=5.0).contains(&event.score)
        || event.model_version.is_empty()
        || event.model_version.len() > 100
        || event.event_key.len() != 64
        || !event.event_key.bytes().all(|byte| byte.is_ascii_hexdigit())
        || !event.explanation.is_object()
    {
        return Err(ApiError::Validation("invalid advisory event".into()));
    }

    let mut tx = pool.begin().await.map_err(|_| ApiError::DatabaseUnavailable)?;
    set_tenant(&mut tx, event.tenant_id).await?;

    let active: bool = sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT 1 FROM sessions
            WHERE id = $1 AND tenant_id = $2 AND expiry > now() AND revoked_at IS NULL
        )",
    )
    .bind(event.session_id)
    .bind(event.tenant_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|_| ApiError::DatabaseUnavailable)?;
    if !active {
        return Err(ApiError::Unauthorized);
    }

    let risk_id = Uuid::new_v4();
    let inserted = sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO risk_events
           (id, tenant_id, session_id, score, model_version, explanation, disposition, event_key)
         VALUES ($1, $2, $3, $4, $5, $6, 'open', $7)
         ON CONFLICT (tenant_id, session_id, model_version, event_key) DO NOTHING
         RETURNING id",
    )
    .bind(risk_id)
    .bind(event.tenant_id)
    .bind(event.session_id)
    .bind(event.score)
    .bind(&event.model_version)
    .bind(&event.explanation)
    .bind(&event.event_key)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|_| ApiError::DatabaseUnavailable)?;
    let Some(risk_id) = inserted else {
        tx.commit().await.map_err(|_| ApiError::DatabaseUnavailable)?;
        return Ok(false);
    };

    let published = sqlx::query(
        "UPDATE session_telemetry_windows
         SET published_at = now(), published_model_version = $4
         WHERE tenant_id = $1 AND session_id = $2 AND window_ended_at = $3
           AND published_at IS NULL",
    )
    .bind(event.tenant_id)
    .bind(event.session_id)
    .bind(event.window_ended_at)
    .bind(&event.model_version)
    .execute(&mut *tx)
    .await
    .map_err(|_| ApiError::DatabaseUnavailable)?;
    if published.rows_affected() != 1 {
        return Err(ApiError::Conflict);
    }

    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 20261228))")
        .bind(event.tenant_id.to_string())
        .execute(&mut *tx)
        .await
        .map_err(|_| ApiError::DatabaseUnavailable)?;
    let previous = sqlx::query_scalar::<_, String>(
        "SELECT event_hash FROM audit_events
         WHERE tenant_id = $1 ORDER BY timestamp DESC, id DESC LIMIT 1",
    )
    .bind(event.tenant_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|_| ApiError::DatabaseUnavailable)?
    .unwrap_or_else(|| "0".repeat(64));

    let audit_id = Uuid::new_v4();
    let timestamp = Utc::now();
    let timestamp_text = timestamp.to_rfc3339_opts(SecondsFormat::Nanos, true);
    let metadata = serde_json::json!({
        "advisory_only": true,
        "model_version": event.model_version,
        "event_key": event.event_key,
        "score": event.score,
        "session_id": event.session_id
    });
    let payload = format!(
        "pragya-audit-v1\n{}\n\nrisk_event\n{}\nadvisory_risk_event_created\nallow\n{}\n{}",
        event.tenant_id, risk_id, timestamp_text, metadata
    );
    let mut hasher = Sha256::new();
    hasher.update(previous.as_bytes());
    hasher.update(payload.as_bytes());
    let event_hash = hex::encode(hasher.finalize());
    sqlx::query(
        "INSERT INTO audit_events
           (id, tenant_id, session_id, actor_id, resource_type, resource_id,
            action, outcome, metadata, timestamp, prev_hash, event_hash)
         VALUES ($1, $2, $3, NULL, 'risk_event', $4,
                 'advisory_risk_event_created', 'allow', $5, $6, $7, $8)",
    )
    .bind(audit_id)
    .bind(event.tenant_id)
    .bind(event.session_id)
    .bind(risk_id)
    .bind(metadata)
    .bind(timestamp)
    .bind(previous)
    .bind(event_hash)
    .execute(&mut *tx)
    .await
    .map_err(|_| ApiError::DatabaseUnavailable)?;

    tx.commit().await.map_err(|_| ApiError::DatabaseUnavailable)?;
    Ok(true)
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
