use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;

use crate::{
    crm::models::{
        AssignLeadRequest, CreateTaskRequest, IntakeRequest, LeadDetailResponse,
        LeadsListResponse, LeadsQuery, MaskedLead, TaskSummary, UpdateStageRequest,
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
    let result = state.crm.list_leads(&actor, query).await?;
    Ok(Json(result))
}

/// `GET /leads/{id}` — scoped masked lead detail.
pub async fn get_lead(
    State(state): State<AppState>,
    actor: ActorContext,
    Path(id): Path<Uuid>,
) -> Result<Json<LeadDetailResponse>, ApiError> {
    let detail = state.crm.get_lead(&actor, id).await?;
    Ok(Json(detail))
}

/// `PATCH /leads/{id}/stage` — authorized pipeline stage transition.
pub async fn update_lead_stage(
    State(state): State<AppState>,
    actor: ActorContext,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateStageRequest>,
) -> Result<Json<MaskedLead>, ApiError> {
    let updated = state.crm.update_stage(&actor, id, req).await?;
    Ok(Json(updated))
}

/// `POST /leads/{id}/assign` — team lead / manager lead allocation.
pub async fn assign_lead(
    State(state): State<AppState>,
    actor: ActorContext,
    Path(id): Path<Uuid>,
    Json(req): Json<AssignLeadRequest>,
) -> Result<Json<MaskedLead>, ApiError> {
    let updated = state.crm.assign_lead(&actor, id, req).await?;
    Ok(Json(updated))
}

/// Managers can clear a possible duplicate flag after reviewing the lead.
pub async fn clear_duplicate_review(
    State(state): State<AppState>,
    actor: ActorContext,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    state.crm.clear_duplicate_review(&actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Creates a due-dated follow-up for an accessible, assigned lead.
pub async fn create_task(
    State(state): State<AppState>,
    actor: ActorContext,
    Path(id): Path<Uuid>,
    Json(req): Json<CreateTaskRequest>,
) -> Result<(StatusCode, Json<TaskSummary>), ApiError> {
    let task = state.crm.create_task(&actor, id, req).await?;
    Ok((StatusCode::CREATED, Json(task)))
}

/// Completes a follow-up within the actor's current lead scope.
pub async fn complete_task(
    State(state): State<AppState>,
    actor: ActorContext,
    Path((id, task_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    state.crm.complete_task(&actor, id, task_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
