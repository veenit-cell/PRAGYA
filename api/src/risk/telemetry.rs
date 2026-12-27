use chrono::{DateTime, Utc};
use serde_json::Value;
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{error::ApiError, risk_inference::{self, RiskFeatures, SessionWindow}, risk_store};

/// Materialize closed UTC 15-minute session windows from redacted audit events.
/// The restricted audit role can see only tenant ids, minimal session/user fields,
/// and audit records under the transaction-local tenant RLS setting.
pub async fn materialize_completed_windows_for_tenant(
    pool: &PgPool,
    tenant_id: Uuid,
    now: DateTime<Utc>,
) -> Result<u64, ApiError> {
    let mut inserted_total = 0_u64;
    {
        let mut tx = pool.begin().await.map_err(|_| ApiError::DatabaseUnavailable)?;
        set_tenant(&mut tx, tenant_id).await?;
        let rows = sqlx::query_as::<_, (Uuid, DateTime<Utc>, DateTime<Utc>, String, Value)>(
            r#"
            WITH source AS (
                SELECT a.tenant_id, a.session_id, a.timestamp, a.action, a.outcome,
                       a.resource_type, a.resource_id, a.metadata,
                       date_bin(interval '15 minutes', a.timestamp,
                                timestamptz '2000-01-01 00:00:00+00') AS bucket_start
                FROM audit_events a
                WHERE a.tenant_id = $1
                  AND a.session_id IS NOT NULL
                  AND a.timestamp >= $2::timestamptz - interval '30 days'
                  AND a.timestamp < date_bin(interval '15 minutes', $2::timestamptz,
                                             timestamptz '2000-01-01 00:00:00+00')
            ), view_sequence AS (
                SELECT s.tenant_id, s.session_id, s.bucket_start, s.timestamp,
                       s.resource_id, s.metadata,
                       lag(s.timestamp) OVER (
                           PARTITION BY s.tenant_id, s.session_id, s.bucket_start
                           ORDER BY s.timestamp, s.resource_id
                       ) AS prior_view_at,
                       lag(s.metadata->>'device_ip_fingerprint') OVER (
                           PARTITION BY s.tenant_id, s.session_id, s.bucket_start
                           ORDER BY s.timestamp, s.resource_id
                       ) AS prior_ip_fingerprint
                FROM source s
                WHERE s.resource_type = 'lead' AND s.action = 'view'
            ), view_stats AS (
                SELECT tenant_id, session_id, bucket_start,
                       count(*)::double precision AS view_count,
                       count(DISTINCT resource_id)::double precision AS unique_views,
                       coalesce(max((metadata->>'pagination_depth')::double precision)
                           FILTER (WHERE metadata ? 'pagination_depth'), 1.0) AS page_depth,
                       coalesce(avg(extract(epoch FROM (timestamp - prior_view_at)) * 1000.0)
                           FILTER (WHERE prior_view_at IS NOT NULL), 0.0) AS mean_inter_view_ms,
                       count(*) FILTER (WHERE metadata->>'device_ip_fingerprint' IS NOT NULL
                                          AND prior_ip_fingerprint IS NOT NULL
                                          AND metadata->>'device_ip_fingerprint' <> prior_ip_fingerprint)::double precision AS ip_switches
                FROM view_sequence
                GROUP BY tenant_id, session_id, bucket_start
            ), window_stats AS (
                SELECT s.tenant_id, s.session_id, s.bucket_start,
                       s.bucket_start + interval '15 minutes' AS bucket_end,
                       u.role,
                       count(*) FILTER (WHERE s.action = 'export_denied' AND s.outcome = 'deny')::double precision AS denied_exports,
                       count(*) FILTER (WHERE s.action = 'scope_denied' AND s.outcome = 'deny')::double precision AS denied_scope,
                       coalesce(avg(CASE WHEN extract(hour FROM s.timestamp AT TIME ZONE 'UTC') < 8
                                              OR extract(hour FROM s.timestamp AT TIME ZONE 'UTC') >= 18
                                         THEN 1.0 ELSE 0.0 END), 0.0) AS off_hours
                FROM source s
                JOIN sessions ses ON ses.id = s.session_id AND ses.tenant_id = s.tenant_id
                JOIN users u ON u.id = ses.user_id AND u.tenant_id = ses.tenant_id
                WHERE ses.revoked_at IS NULL AND ses.expiry > $2::timestamptz
                GROUP BY s.tenant_id, s.session_id, s.bucket_start, u.role
            )
            SELECT w.session_id, w.bucket_start, w.bucket_end, w.role,
                   jsonb_build_object(
                       'record_view_count', coalesce(v.view_count, 0.0),
                       'unique_lead_ratio', CASE WHEN coalesce(v.view_count, 0.0) = 0.0
                                                 THEN 0.0 ELSE v.unique_views / v.view_count END,
                       'pagination_depth_max', coalesce(v.page_depth, 1.0),
                       'denied_export_attempts', w.denied_exports,
                       'denied_scope_attempts', w.denied_scope,
                       'off_hours_fraction', w.off_hours,
                       'mean_inter_view_ms', greatest(coalesce(v.mean_inter_view_ms, 0.0), 0.0),
                       'device_ip_switch_count', coalesce(v.ip_switches, 0.0)
                   )
            FROM window_stats w
            LEFT JOIN view_stats v USING (tenant_id, session_id, bucket_start)
            WHERE w.bucket_end <= $2::timestamptz
              AND coalesce(v.view_count, 0.0) + w.denied_exports + w.denied_scope > 0
            ORDER BY w.bucket_end, w.session_id
            "#,
        )
        .bind(tenant_id)
        .bind(now)
        .fetch_all(&mut *tx)
        .await
        .map_err(|_| ApiError::DatabaseUnavailable)?;

        for (session_id, started_at, ended_at, role, features) in rows {
            let key_material = format!("{tenant_id}:{session_id}:{}", ended_at.to_rfc3339());
            let event_key = hex::encode(Sha256::digest(key_material.as_bytes()));
            let inserted = sqlx::query(
                "INSERT INTO session_telemetry_windows
                   (tenant_id, session_id, window_started_at, window_ended_at, role,
                    features, event_key, completed_at)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $4)
                 ON CONFLICT (tenant_id, session_id, event_key) DO NOTHING",
            )
            .bind(tenant_id)
            .bind(session_id)
            .bind(started_at)
            .bind(ended_at)
            .bind(role)
            .bind(features)
            .bind(event_key)
            .execute(&mut *tx)
            .await
            .map_err(|_| ApiError::DatabaseUnavailable)?;
            inserted_total = inserted_total.saturating_add(inserted.rows_affected());
        }
        tx.commit().await.map_err(|_| ApiError::DatabaseUnavailable)?;
    }
    Ok(inserted_total)
}

/// Score and persist up to 50 completed windows for one authorized tenant. The risk
/// insert and audit append share a transaction; no inference result changes CRM access.
pub async fn publish_pending_windows(
    pool: &PgPool,
    tenant_id: Uuid,
    now: DateTime<Utc>,
) -> Result<u64, ApiError> {
    let mut tx = pool.begin().await.map_err(|_| ApiError::DatabaseUnavailable)?;
    set_tenant(&mut tx, tenant_id).await?;
    let rows = sqlx::query_as::<_, (Uuid, DateTime<Utc>, DateTime<Utc>, Value)>(
        "SELECT session_id, window_started_at, window_ended_at, features
         FROM session_telemetry_windows
         WHERE tenant_id = $1 AND published_at IS NULL AND window_ended_at <= $2::timestamptz
           AND window_ended_at >= $2::timestamptz - interval '30 days'
         ORDER BY window_ended_at, session_id LIMIT 50",
    )
    .bind(tenant_id)
    .bind(now)
    .fetch_all(&mut *tx)
    .await
    .map_err(|_| ApiError::DatabaseUnavailable)?;
    tx.commit().await.map_err(|_| ApiError::DatabaseUnavailable)?;

    let mut risk_count = 0_u64;
    for (session_id, window_started_at, window_ended_at, features_json) in rows {
        let values: RiskFeatures = serde_json::from_value(features_json)
            .map_err(|_| ApiError::DatabaseUnavailable)?;
        let window = SessionWindow {
            tenant_id,
            session_id,
            window_started_at,
            window_ended_at,
            values,
        };
        if let Some(event) = risk_inference::score_window(&window)
            .map_err(|_| ApiError::Validation("invalid telemetry window".into()))?
        {
            if risk_store::insert_risk_and_audit_once(pool, &event).await? {
                risk_count = risk_count.saturating_add(1);
            }
        } else {
            let mut mark_tx = pool.begin().await.map_err(|_| ApiError::DatabaseUnavailable)?;
            set_tenant(&mut mark_tx, tenant_id).await?;
            sqlx::query(
                "UPDATE session_telemetry_windows
                 SET published_at = now(), published_model_version = $4
                 WHERE tenant_id = $1 AND session_id = $2 AND window_ended_at = $3
                   AND published_at IS NULL",
            )
            .bind(tenant_id)
            .bind(session_id)
            .bind(window_ended_at)
            .bind(risk_inference::MODEL_VERSION)
            .execute(&mut *mark_tx)
            .await
            .map_err(|_| ApiError::DatabaseUnavailable)?;
            mark_tx.commit().await.map_err(|_| ApiError::DatabaseUnavailable)?;
        }
    }
    Ok(risk_count)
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
