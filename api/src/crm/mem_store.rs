use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};

use chrono::{DateTime, Duration, Utc};
use uuid::Uuid;

use crate::{
    crm::{
        models::{
            AssignLeadRequest, CounsellorSummary, CounsellorsListResponse, CounsellorsQuery,
            CreateTaskRequest, IntakeRequest, LeadDetailResponse, LeadStage, LeadsListResponse,
            LeadsQuery, ManagerAnalyticsResponse, MaskedLead, StageCount, TaskSummary,
            UpdateStageRequest,
        },
        pipeline::validate_stage_transition,
        seed::{
            seed_base_timestamp, seed_leads, seed_users, SeedUser, TENANT_ID, TENANT_SLUG,
        },
        store::{is_open_stage, pick_least_loaded_counsellor, BoxFuture, CrmRepository},
    },
    error::ApiError,
    policy::{
        can_access_lead, can_assign_lead, require_duplicate_reviewer, require_manager,
        validate_pagination, ActorContext, Role,
    },
    vault::{SealedContact, VaultCrypto},
};

#[derive(Clone)]
struct StoredLead {
    lead: MaskedLead,
    sealed_pii: SealedContact,
    duplicate_review_pending: bool,
    tasks: Vec<TaskSummary>,
}

#[derive(Default)]
struct MemState {
    tenants_by_slug: HashMap<String, Uuid>,
    users: HashMap<Uuid, SeedUser>,
    leads: HashMap<Uuid, StoredLead>,
    lead_order: Vec<Uuid>,
}

/// Deterministic in-memory CRM store for fast local unit/integration tests without Postgres.
pub struct MemCrmStore {
    state: Arc<RwLock<MemState>>,
    vault: VaultCrypto,
}

impl MemCrmStore {
    pub fn new_seeded(vault: VaultCrypto) -> Self {
        let mut st = MemState::default();
        st.tenants_by_slug.insert(TENANT_SLUG.to_string(), TENANT_ID);

        for u in seed_users() {
            st.users.insert(u.id, u);
        }

        let base_ts = seed_base_timestamp();
        for (idx, spec) in seed_leads().into_iter().enumerate() {
            let ts: DateTime<Utc> = base_ts + Duration::hours(idx as i64);
            let sealed = vault
                .seal_contact(TENANT_ID, spec.id, Some(spec.phone), Some(spec.email))
                .expect("synthetic seed contact");

            let masked_lead = MaskedLead {
                id: spec.id,
                tenant_id: TENANT_ID,
                team_id: Some(spec.team_id),
                owner_id: Some(spec.owner_id),
                display_name: spec.display_name.to_string(),
                programme: spec.programme.to_string(),
                source: spec.source.to_string(),
                stage: spec.stage,
                masked_phone: sealed.masked_phone.clone(),
                masked_email: sealed.masked_email.clone(),
                created_at: ts,
                updated_at: ts,
            };

            let task = TaskSummary {
                id: Uuid::from_u128(0x2026_0005_0000_0000_0000_0000_0000_0000 + (idx as u128 + 1)),
                title: "Initial admissions follow-up".to_string(),
                status: "open".to_string(),
                due_at: ts + Duration::days(1),
            };

            st.lead_order.push(spec.id);
            st.leads.insert(
                spec.id,
                StoredLead {
                    lead: masked_lead,
                    sealed_pii: sealed,
                    duplicate_review_pending: false,
                    tasks: vec![task],
                },
            );
        }

        Self {
            state: Arc::new(RwLock::new(st)),
            vault,
        }
    }
}

impl CrmRepository for MemCrmStore {
    fn intake_lead(&self, req: IntakeRequest) -> BoxFuture<'_, Result<MaskedLead, ApiError>> {
        Box::pin(async move {
            req.validate()?;
            let mut st = self.state.write().map_err(|_| ApiError::Config)?;

            let slug = req.tenant_slug.as_deref().unwrap_or(TENANT_SLUG);
            let tenant_id = *st
                .tenants_by_slug
                .get(slug)
                .ok_or(ApiError::NotFound)?;

            let candidates: Vec<(Uuid, Option<Uuid>, usize)> = st
                .users
                .values()
                .filter(|u| {
                    u.tenant_id == tenant_id
                        && u.active
                        && u.role == Role::Counsellor
                        && req.team_id.is_none_or(|t| u.team_id == Some(t))
                })
                .map(|u| {
                    let open_count = st
                        .leads
                        .values()
                        .filter(|sl| {
                            sl.lead.tenant_id == tenant_id
                                && sl.lead.owner_id == Some(u.id)
                                && is_open_stage(sl.lead.stage)
                        })
                        .count();
                    (u.id, u.team_id, open_count)
                })
                .collect();

            let (owner_id, team_id) = pick_least_loaded_counsellor(&candidates)
                .ok_or_else(|| ApiError::Validation("no active counsellor available for allocation".to_string()))?;

            let lead_id = Uuid::new_v4();
            let now = Utc::now();
            let sealed = self
                .vault
                .seal_contact(
                    tenant_id,
                    lead_id,
                    req.phone.as_deref(),
                    req.email.as_deref(),
                )
                .map_err(|e| ApiError::Validation(e.to_string()))?;

            let duplicate_review_pending = st.leads.values().any(|existing| {
                existing.lead.tenant_id == tenant_id
                    && sealed.match_tokens.iter().any(|token| {
                        existing.sealed_pii.match_tokens.contains(token)
                    })
            });

            let lead = MaskedLead {
                id: lead_id,
                tenant_id,
                team_id,
                owner_id: Some(owner_id),
                display_name: req.display_name.trim().to_string(),
                programme: req.programme.trim().to_string(),
                source: req.source.trim().to_string(),
                stage: LeadStage::New,
                masked_phone: sealed.masked_phone.clone(),
                masked_email: sealed.masked_email.clone(),
                created_at: now,
                updated_at: now,
            };

            st.lead_order.push(lead_id);
            st.leads.insert(
                lead_id,
                StoredLead {
                    lead: lead.clone(),
                    sealed_pii: sealed,
                    duplicate_review_pending,
                    tasks: vec![],
                },
            );

            Ok(lead)
        })
    }

    fn list_leads<'a>(
        &'a self,
        actor: &'a ActorContext,
        query: LeadsQuery,
    ) -> BoxFuture<'a, Result<LeadsListResponse, ApiError>> {
        Box::pin(async move {
            let (limit, offset) = validate_pagination(query.limit, query.offset)?;
            let stage_filter = match query.stage.as_deref() {
                Some(raw) if !raw.trim().is_empty() => Some(
                    LeadStage::parse(raw).ok_or_else(|| {
                        ApiError::Validation(format!("invalid stage filter '{raw}'"))
                    })?,
                ),
                _ => None,
            };

            let st = self.state.read().map_err(|_| ApiError::Config)?;
            let mut scoped: Vec<MaskedLead> = st
                .lead_order
                .iter()
                .filter_map(|id| st.leads.get(id))
                .map(|sl| &sl.lead)
                .filter(|lead| {
                    can_access_lead(actor, lead.tenant_id, lead.team_id, lead.owner_id).is_ok()
                })
                .filter(|lead| stage_filter.is_none_or(|s| lead.stage == s))
                .cloned()
                .collect();

            scoped.sort_by(|a, b| b.created_at.cmp(&a.created_at).then_with(|| a.id.cmp(&b.id)));
            let total_in_scope = scoped.len();
            let items = scoped
                .into_iter()
                .skip(offset as usize)
                .take(limit as usize)
                .collect();

            Ok(LeadsListResponse {
                items,
                limit,
                offset,
                total_in_scope,
            })
        })
    }

    fn list_counsellors<'a>(
        &'a self,
        actor: &'a ActorContext,
        query: CounsellorsQuery,
    ) -> BoxFuture<'a, Result<CounsellorsListResponse, ApiError>> {
        Box::pin(async move {
            let team_filter = crate::policy::counsellor_list_team(actor, query.team_id)?;
            let st = self.state.read().map_err(|_| ApiError::Config)?;
            let mut items: Vec<CounsellorSummary> = st
                .users
                .values()
                .filter(|user| {
                    user.tenant_id == actor.tenant_id
                        && user.active
                        && user.role == Role::Counsellor
                        && team_filter.is_none_or(|team_id| user.team_id == Some(team_id))
                })
                .map(|user| CounsellorSummary {
                    id: user.id,
                    display_name: user.display_name.to_string(),
                    team_id: user.team_id,
                })
                .collect();
            items.sort_by(|a, b| a.display_name.cmp(&b.display_name).then_with(|| a.id.cmp(&b.id)));
            items.truncate(50);
            Ok(CounsellorsListResponse { items })
        })
    }

    fn manager_analytics<'a>(
        &'a self,
        actor: &'a ActorContext,
    ) -> BoxFuture<'a, Result<ManagerAnalyticsResponse, ApiError>> {
        Box::pin(async move {
            require_manager(actor)?;
            let st = self.state.read().map_err(|_| ApiError::Config)?;
            let leads: Vec<&MaskedLead> = st
                .leads
                .values()
                .filter(|stored| stored.lead.tenant_id == actor.tenant_id)
                .map(|stored| &stored.lead)
                .collect();
            let stages = [
                LeadStage::New,
                LeadStage::Contacted,
                LeadStage::Qualified,
                LeadStage::CounsellingScheduled,
                LeadStage::ApplicationStarted,
                LeadStage::Enrolled,
                LeadStage::ClosedLost,
            ];
            Ok(ManagerAnalyticsResponse {
                total_leads: leads.len() as i64,
                stage_counts: stages
                    .into_iter()
                    .map(|stage| StageCount {
                        stage,
                        count: leads.iter().filter(|lead| lead.stage == stage).count() as i64,
                    })
                    .collect(),
            })
        })
    }

    fn get_lead<'a>(
        &'a self,
        actor: &'a ActorContext,
        lead_id: Uuid,
    ) -> BoxFuture<'a, Result<LeadDetailResponse, ApiError>> {
        Box::pin(async move {
            let st = self.state.read().map_err(|_| ApiError::Config)?;
            let stored = st.leads.get(&lead_id).ok_or(ApiError::NotFound)?;
            can_access_lead(
                actor,
                stored.lead.tenant_id,
                stored.lead.team_id,
                stored.lead.owner_id,
            )?;

            Ok(LeadDetailResponse {
                lead: stored.lead.clone(),
                duplicate_review_pending: (actor.role == Role::Manager)
                    .then_some(stored.duplicate_review_pending),
                open_tasks: stored
                    .tasks
                    .iter()
                    .filter(|t| t.status == "open")
                    .cloned()
                    .collect(),
            })
        })
    }

    fn clear_duplicate_review<'a>(
        &'a self,
        actor: &'a ActorContext,
        lead_id: Uuid,
    ) -> BoxFuture<'a, Result<(), ApiError>> {
        Box::pin(async move {
            require_duplicate_reviewer(actor)?;
            let mut st = self.state.write().map_err(|_| ApiError::Config)?;
            let stored = st.leads.get_mut(&lead_id).ok_or(ApiError::NotFound)?;
            if stored.lead.tenant_id != actor.tenant_id {
                return Err(ApiError::NotFound);
            }
            stored.duplicate_review_pending = false;
            Ok(())
        })
    }

    fn create_task<'a>(
        &'a self,
        actor: &'a ActorContext,
        lead_id: Uuid,
        req: CreateTaskRequest,
    ) -> BoxFuture<'a, Result<TaskSummary, ApiError>> {
        Box::pin(async move {
            req.validate()?;
            let mut st = self.state.write().map_err(|_| ApiError::Config)?;
            let stored = st.leads.get_mut(&lead_id).ok_or(ApiError::NotFound)?;
            can_access_lead(actor, stored.lead.tenant_id, stored.lead.team_id, stored.lead.owner_id)?;
            if stored.lead.owner_id.is_none() {
                return Err(ApiError::Validation("lead must have an owner before scheduling a task".to_string()));
            }
            let task = TaskSummary {
                id: Uuid::new_v4(),
                title: req.title.trim().to_string(),
                status: "open".to_string(),
                due_at: req.due_at,
            };
            stored.tasks.push(task.clone());
            Ok(task)
        })
    }

    fn complete_task<'a>(
        &'a self,
        actor: &'a ActorContext,
        lead_id: Uuid,
        task_id: Uuid,
    ) -> BoxFuture<'a, Result<(), ApiError>> {
        Box::pin(async move {
            let mut st = self.state.write().map_err(|_| ApiError::Config)?;
            let stored = st.leads.get_mut(&lead_id).ok_or(ApiError::NotFound)?;
            can_access_lead(actor, stored.lead.tenant_id, stored.lead.team_id, stored.lead.owner_id)?;
            let task = stored.tasks.iter_mut().find(|t| t.id == task_id).ok_or(ApiError::NotFound)?;
            match task.status.as_str() {
                "open" => task.status = "completed".to_string(),
                "completed" => {}
                _ => return Err(ApiError::InvalidTransition("cancelled task cannot be completed".to_string())),
            }
            Ok(())
        })
    }

    fn update_stage<'a>(
        &'a self,
        actor: &'a ActorContext,
        lead_id: Uuid,
        req: UpdateStageRequest,
    ) -> BoxFuture<'a, Result<MaskedLead, ApiError>> {
        Box::pin(async move {
            let mut st = self.state.write().map_err(|_| ApiError::Config)?;
            let stored = st.leads.get_mut(&lead_id).ok_or(ApiError::NotFound)?;
            can_access_lead(
                actor,
                stored.lead.tenant_id,
                stored.lead.team_id,
                stored.lead.owner_id,
            )?;
            validate_stage_transition(stored.lead.stage, req.stage, actor.role)?;

            stored.lead.stage = req.stage;
            stored.lead.updated_at = Utc::now();
            Ok(stored.lead.clone())
        })
    }

    fn assign_lead<'a>(
        &'a self,
        actor: &'a ActorContext,
        lead_id: Uuid,
        req: AssignLeadRequest,
    ) -> BoxFuture<'a, Result<MaskedLead, ApiError>> {
        Box::pin(async move {
            let mut st = self.state.write().map_err(|_| ApiError::Config)?;
            let target_user = st
                .users
                .get(&req.owner_id)
                .ok_or_else(|| ApiError::Validation("target owner user not found".to_string()))?
                .clone();

            let stored = st.leads.get_mut(&lead_id).ok_or(ApiError::NotFound)?;
            can_assign_lead(
                actor,
                stored.lead.tenant_id,
                stored.lead.team_id,
                target_user.tenant_id,
                target_user.team_id,
                target_user.active,
                target_user.role,
            )?;

            stored.lead.owner_id = Some(target_user.id);
            stored.lead.team_id = target_user.team_id;
            stored.lead.updated_at = Utc::now();
            Ok(stored.lead.clone())
        })
    }
}
