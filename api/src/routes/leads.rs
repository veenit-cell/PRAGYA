use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;

use crate::{
    audit::{record_aggregate_view, record_record_views, reserve_session_read_budget},
    crm::models::{
        AssignLeadRequest, ChannelActionRequest, CreateTaskRequest, IntakeRequest, LeadDetailResponse,
        CounsellorsQuery, CounsellorsListResponse, LeadsListResponse, LeadsQuery,
        ManagerAnalyticsResponse, MaskedLead, TaskSummary, TimelineEntry, TimelineResponse,
        UpdateStageRequest,
    },
    error::ApiError,
    policy::ActorContext,
    AppState,
};

/// `POST /intake` — restricted public lead capture with automatic allocation.
pub async fn create_intake(
    State(state): State<AppState>,
    Json(req): Json<IntakeRequest>,
) -> Result<(StatusCode, Json<MaskedLead>), ApiError> {
    let lead = state.crm.intake_lead(req).await?;
    Ok((StatusCode::CREATED, Json(lead)))
}

/// `GET /leads` — scoped, bounded masked lead list.
pub async fn list_leads(
    State(state): State<AppState>,
    actor: ActorContext,
    Query(query): Query<LeadsQuery>,
) -> Result<Json<LeadsListResponse>, ApiError> {
    let page_limit = query.limit.unwrap_or(crate::policy::DEFAULT_PAGE_LIMIT).max(1);
    let page_depth = query.offset.unwrap_or(0) / page_limit + 1;
    let result = audit_scope_result(&state, &actor, state.crm.list_leads(&actor, query).await).await?;
    let ids: Vec<Uuid> = result.items.iter().map(|lead| lead.id).collect();
    if let Some(pool) = state.db.as_ref() {
        reserve_session_read_budget(pool, &actor, ids.len()).await?;
    }
    record_record_views(state.audit_db.as_ref(), state.db.is_some(), &actor, "lead", &ids, page_depth).await?;
    Ok(Json(result))
}

/// `GET /counsellors` — list active counsellors within the actor's allowed team/tenant scope.
pub async fn list_counsellors(
    State(state): State<AppState>,
    actor: ActorContext,
    Query(query): Query<CounsellorsQuery>,
) -> Result<Json<CounsellorsListResponse>, ApiError> {
    let result = audit_scope_result(&state, &actor, state.crm.list_counsellors(&actor, query).await).await?;
    Ok(Json(result))
}

/// `GET /manager/analytics` — all-tenant pipeline totals computed by PostgreSQL.
pub async fn manager_analytics(
    State(state): State<AppState>,
    actor: ActorContext,
) -> Result<Json<ManagerAnalyticsResponse>, ApiError> {
    let result = state.crm.manager_analytics(&actor).await?;
    record_aggregate_view(
        state.audit_db.as_ref(),
        state.db.is_some(),
        &actor,
        "lead_funnel",
    )
    .await?;
    Ok(Json(result))
}

/// `GET /leads/{id}` — scoped masked lead detail.
pub async fn get_lead(
    State(state): State<AppState>,
    actor: ActorContext,
    Path(id): Path<Uuid>,
) -> Result<Json<LeadDetailResponse>, ApiError> {
    let detail = audit_scope_result(&state, &actor, state.crm.get_lead(&actor, id).await).await?;
    if let Some(pool) = state.db.as_ref() {
        reserve_session_read_budget(pool, &actor, 1).await?;
    }
    record_record_views(state.audit_db.as_ref(), state.db.is_some(), &actor, "lead", &[id], 1).await?;
    Ok(Json(detail))
}

/// `GET /leads/{id}/timeline` — bounded, tenant and lead scoped redacted interactions.
pub async fn get_timeline(
    State(state): State<AppState>,
    actor: ActorContext,
    Path(id): Path<Uuid>,
    Query(query): Query<LeadsQuery>,
) -> Result<Json<TimelineResponse>, ApiError> {
    let (limit, offset) = crate::policy::validate_pagination(query.limit, query.offset)?;
    audit_scope_result(&state, &actor, state.crm.get_lead(&actor, id).await).await?;
    if let Some(pool) = state.db.as_ref() {
        reserve_session_read_budget(pool, &actor, 1).await?;
    }
    record_record_views(state.audit_db.as_ref(), state.db.is_some(), &actor, "lead", &[id], offset / limit.max(1) + 1).await?;
    let Some(pool) = state.db.as_ref() else {
        return Ok(Json(TimelineResponse { items: vec![], limit, offset, total_in_scope: 0 }));
    };
    let mut tx = pool.begin().await.map_err(|_| ApiError::DatabaseUnavailable)?;
    sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
        .bind(actor.tenant_id.to_string()).execute(&mut *tx).await
        .map_err(|_| ApiError::DatabaseUnavailable)?;
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM interactions WHERE tenant_id = $1 AND lead_id = $2")
        .bind(actor.tenant_id).bind(id).fetch_one(&mut *tx).await
        .map_err(|_| ApiError::DatabaseUnavailable)?;
    let rows = sqlx::query_as::<_, (Uuid, Uuid, String, String, String, bool, String, Option<String>, chrono::DateTime<chrono::Utc>)>(
        "SELECT id, lead_id, channel, direction, status, is_simulated, redacted_summary, provider_ref, created_at
         FROM interactions WHERE tenant_id = $1 AND lead_id = $2
         ORDER BY created_at DESC, id DESC LIMIT $3 OFFSET $4",
    ).bind(actor.tenant_id).bind(id).bind(i64::from(limit)).bind(i64::from(offset))
        .fetch_all(&mut *tx).await.map_err(|_| ApiError::DatabaseUnavailable)?;
    tx.commit().await.map_err(|_| ApiError::DatabaseUnavailable)?;
    Ok(Json(TimelineResponse {
        items: rows.into_iter().map(|(id, lead_id, channel, direction, status, is_simulated, redacted_summary, provider_ref, created_at)| TimelineEntry {
            id, lead_id, channel, direction, status, is_simulated, redacted_summary, provider_ref, created_at,
        }).collect(),
        limit, offset, total_in_scope: usize::try_from(total).unwrap_or(usize::MAX),
    }))
}

/// `POST /leads/{id}/actions` — consent-gated, idempotent simulator queue entry.
/// This never contacts an external provider; returned state is explicitly simulated.
pub async fn queue_channel_action(
    State(state): State<AppState>,
    actor: ActorContext,
    Path(id): Path<Uuid>,
    Json(req): Json<ChannelActionRequest>,
) -> Result<(StatusCode, Json<TimelineEntry>), ApiError> {
    req.validate()?;
    audit_scope_result(&state, &actor, state.crm.get_lead(&actor, id).await).await?;
    let Some(pool) = state.db.as_ref() else { return Err(ApiError::DatabaseUnavailable); };
    let mut tx = pool.begin().await.map_err(|_| ApiError::DatabaseUnavailable)?;
    sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
        .bind(actor.tenant_id.to_string()).execute(&mut *tx).await
        .map_err(|_| ApiError::DatabaseUnavailable)?;
    let consented: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM consent WHERE tenant_id = $1 AND lead_id = $2 AND purpose = 'admissions_counselling' AND channel = $3 AND status = 'granted')",
    ).bind(actor.tenant_id).bind(id).bind(req.channel.as_str()).fetch_one(&mut *tx).await
        .map_err(|_| ApiError::DatabaseUnavailable)?;
    if !consented { return Err(ApiError::Forbidden("channel consent is not granted")); }
    let existing: Option<(Uuid, Uuid, String, String, String, bool, String, Option<String>, chrono::DateTime<chrono::Utc>)> = sqlx::query_as(
        "SELECT i.id, i.lead_id, i.channel, i.direction, i.status, i.is_simulated, i.redacted_summary, i.provider_ref, i.created_at
         FROM outbox o JOIN interactions i ON i.id = o.interaction_id
         WHERE o.idempotency_key = $1 AND o.tenant_id = $2",
    ).bind(req.idempotency_key.trim()).bind(actor.tenant_id).fetch_optional(&mut *tx).await
        .map_err(|_| ApiError::DatabaseUnavailable)?;
    let row = if let Some(row) = existing {
        if row.1 != id { return Err(ApiError::Conflict); }
        row
    } else {
        let interaction_id = Uuid::new_v4();
        let row: (Uuid, Uuid, String, String, String, bool, String, Option<String>, chrono::DateTime<chrono::Utc>) = sqlx::query_as(
            "INSERT INTO interactions (id, tenant_id, lead_id, actor_id, channel, direction, status, is_simulated, redacted_summary)
             VALUES ($1,$2,$3,$4,$5,'outbound','simulated_sent',true,$6) RETURNING id, lead_id, channel, direction, status, is_simulated, redacted_summary, provider_ref, created_at",
        ).bind(interaction_id).bind(actor.tenant_id).bind(id).bind(actor.user_id).bind(req.channel.as_str()).bind(req.summary.trim())
            .fetch_one(&mut *tx).await.map_err(|_| ApiError::DatabaseUnavailable)?;
        sqlx::query("INSERT INTO outbox (tenant_id, interaction_id, idempotency_key, state) VALUES ($1,$2,$3,'dispatched')")
            .bind(actor.tenant_id).bind(interaction_id).bind(req.idempotency_key.trim()).execute(&mut *tx).await
            .map_err(|_| ApiError::Conflict)?;
        row
    };
    tx.commit().await.map_err(|_| ApiError::DatabaseUnavailable)?;
    crate::audit::record_action(state.audit_db.as_ref(), state.db.is_some(), &actor, "lead", id, "channel_action_queued").await?;
    Ok((StatusCode::ACCEPTED, Json(TimelineEntry {
        id: row.0, lead_id: row.1, channel: row.2, direction: row.3, status: row.4,
        is_simulated: row.5, redacted_summary: row.6, provider_ref: row.7, created_at: row.8,
    })))
}

/// `PATCH /leads/{id}/stage` — authorized pipeline stage transition.
pub async fn update_lead_stage(
    State(state): State<AppState>,
    actor: ActorContext,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateStageRequest>,
) -> Result<Json<MaskedLead>, ApiError> {
    let updated = audit_scope_result(&state, &actor, state.crm.update_stage(&actor, id, req).await).await?;
    Ok(Json(updated))
}

/// `POST /leads/{id}/assign` — team lead / manager lead allocation.
pub async fn assign_lead(
    State(state): State<AppState>,
    actor: ActorContext,
    Path(id): Path<Uuid>,
    Json(req): Json<AssignLeadRequest>,
) -> Result<Json<MaskedLead>, ApiError> {
    let updated = audit_scope_result(&state, &actor, state.crm.assign_lead(&actor, id, req).await).await?;
    Ok(Json(updated))
}

/// Managers can clear a possible duplicate flag after reviewing the lead.
pub async fn clear_duplicate_review(
    State(state): State<AppState>,
    actor: ActorContext,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    audit_scope_result(&state, &actor, state.crm.clear_duplicate_review(&actor, id).await).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Creates a due-dated follow-up for an accessible, assigned lead.
pub async fn create_task(
    State(state): State<AppState>,
    actor: ActorContext,
    Path(id): Path<Uuid>,
    Json(req): Json<CreateTaskRequest>,
) -> Result<(StatusCode, Json<TaskSummary>), ApiError> {
    let task = audit_scope_result(&state, &actor, state.crm.create_task(&actor, id, req).await).await?;
    Ok((StatusCode::CREATED, Json(task)))
}

/// Completes a follow-up within the actor's current lead scope.
pub async fn complete_task(
    State(state): State<AppState>,
    actor: ActorContext,
    Path((id, task_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    audit_scope_result(&state, &actor, state.crm.complete_task(&actor, id, task_id).await).await?;
    Ok(StatusCode::NO_CONTENT)
}


async fn audit_scope_result<T>(
    state: &AppState,
    actor: &ActorContext,
    result: Result<T, ApiError>,
) -> Result<T, ApiError> {
    if let Err(ApiError::Forbidden(reason)) = &result {
        crate::audit::record_denied_scope(
            state.audit_db.as_ref(),
            state.db.is_some(),
            actor,
            reason,
        )
        .await?;
    }
    result
}
