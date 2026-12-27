use std::{future::Future, pin::Pin};

use uuid::Uuid;

use crate::{
    crm::models::{
        AssignLeadRequest, CounsellorsListResponse, CounsellorsQuery, CreateTaskRequest,
        IntakeRequest, LeadDetailResponse, LeadStage, LeadsListResponse, LeadsQuery,
        ManagerAnalyticsResponse, MaskedLead, TaskSummary, UpdateStageRequest,
    },
    error::ApiError,
    policy::ActorContext,
};

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Repository abstraction for Admissions CRM operations.
/// Supports both PostgreSQL (`PgCrmStore`) and deterministic in-memory testing (`MemCrmStore`).
pub trait CrmRepository: Send + Sync {
    fn intake_lead(&self, req: IntakeRequest) -> BoxFuture<'_, Result<MaskedLead, ApiError>>;

    fn list_leads<'a>(
        &'a self,
        actor: &'a ActorContext,
        query: LeadsQuery,
    ) -> BoxFuture<'a, Result<LeadsListResponse, ApiError>>;

    fn list_counsellors<'a>(
        &'a self,
        actor: &'a ActorContext,
        query: CounsellorsQuery,
    ) -> BoxFuture<'a, Result<CounsellorsListResponse, ApiError>>;

    fn manager_analytics<'a>(
        &'a self,
        actor: &'a ActorContext,
    ) -> BoxFuture<'a, Result<ManagerAnalyticsResponse, ApiError>>;

    fn get_lead<'a>(
        &'a self,
        actor: &'a ActorContext,
        lead_id: Uuid,
    ) -> BoxFuture<'a, Result<LeadDetailResponse, ApiError>>;

    fn clear_duplicate_review<'a>(
        &'a self,
        actor: &'a ActorContext,
        lead_id: Uuid,
    ) -> BoxFuture<'a, Result<(), ApiError>>;

    fn create_task<'a>(
        &'a self,
        actor: &'a ActorContext,
        lead_id: Uuid,
        req: CreateTaskRequest,
    ) -> BoxFuture<'a, Result<TaskSummary, ApiError>>;

    fn complete_task<'a>(
        &'a self,
        actor: &'a ActorContext,
        lead_id: Uuid,
        task_id: Uuid,
    ) -> BoxFuture<'a, Result<(), ApiError>>;

    fn update_stage<'a>(
        &'a self,
        actor: &'a ActorContext,
        lead_id: Uuid,
        req: UpdateStageRequest,
    ) -> BoxFuture<'a, Result<MaskedLead, ApiError>>;

    fn assign_lead<'a>(
        &'a self,
        actor: &'a ActorContext,
        lead_id: Uuid,
        req: AssignLeadRequest,
    ) -> BoxFuture<'a, Result<MaskedLead, ApiError>>;
}

/// Pure deterministic least-loaded counsellor selection helper.
/// `candidates` is a slice of `(counsellor_id, team_id, active_lead_count)`.
pub fn pick_least_loaded_counsellor(candidates: &[(Uuid, Option<Uuid>, usize)]) -> Option<(Uuid, Option<Uuid>)> {
    candidates
        .iter()
        .min_by(|a, b| a.2.cmp(&b.2).then_with(|| a.0.cmp(&b.0)))
        .map(|(id, team_id, _)| (*id, *team_id))
}

pub fn is_open_stage(stage: LeadStage) -> bool {
    !matches!(stage, LeadStage::Enrolled | LeadStage::ClosedLost)
}
