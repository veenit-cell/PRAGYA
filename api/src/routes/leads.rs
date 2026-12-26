use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;

use crate::{
    crm::models::{
        AssignLeadRequest, IntakeRequest, LeadDetailResponse, LeadsListResponse, LeadsQuery,
        MaskedLead, UpdateStageRequest,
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
