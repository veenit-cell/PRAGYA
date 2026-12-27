use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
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
        seed::TENANT_SLUG,
        store::{pick_least_loaded_counsellor, BoxFuture, CrmRepository},
    },
    error::ApiError,
    policy::{
        can_access_lead, can_assign_lead, counsellor_list_team, require_duplicate_reviewer,
        require_manager, validate_pagination, ActorContext, Role,
    },
    vault::VaultCrypto,
};

/// PostgreSQL-backed CRM repository enforcing RLS tenant context and role isolation.
pub struct PgCrmStore {
    crm_pool: PgPool,
    vault_pool: PgPool,
    vault: VaultCrypto,
}

impl PgCrmStore {
    pub fn new(crm_pool: PgPool, vault_pool: Option<PgPool>, vault: VaultCrypto) -> Self {
        let vault_pool = vault_pool.unwrap_or_else(|| crm_pool.clone());
        Self {
            crm_pool,
            vault_pool,
            vault,
        }
    }
}

#[derive(FromRow)]
struct LeadRow {
    id: Uuid,
    tenant_id: Uuid,
    team_id: Option<Uuid>,
    owner_id: Option<Uuid>,
    display_name: String,
    programme: String,
    source: String,
    stage: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(FromRow)]
struct MaskedPiiRow {
    lead_id: Uuid,
    masked_phone: Option<String>,
    masked_email: Option<String>,
}

#[derive(FromRow)]
struct CounsellorLoadRow {
    id: Uuid,
    team_id: Option<Uuid>,
    open_count: i64,
}

#[derive(FromRow)]
struct UserScopeRow {
    tenant_id: Uuid,
    team_id: Option<Uuid>,
    active: bool,
    role: String,
}

#[derive(FromRow)]
struct TaskRow {
    id: Uuid,
    title: String,
    status: String,
    due_at: DateTime<Utc>,
}

impl PgCrmStore {
    async fn fetch_masked_pii_map(
        &self,
        tenant_id: Uuid,
        lead_ids: &[Uuid],
    ) -> Result<std::collections::HashMap<Uuid, (Option<String>, Option<String>)>, ApiError> {
        let mut map = std::collections::HashMap::new();
        if lead_ids.is_empty() {
            return Ok(map);
        }

        let mut tx = self
            .vault_pool
            .begin()
            .await
            .map_err(|_| ApiError::DatabaseUnavailable)?;
        sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
            .bind(tenant_id.to_string())
            .execute(&mut *tx)
            .await
            .map_err(|_| ApiError::DatabaseUnavailable)?;

        let rows: Vec<MaskedPiiRow> = sqlx::query_as(
            "SELECT lead_id, masked_phone, masked_email
             FROM student_pii
             WHERE tenant_id = $1 AND lead_id = ANY($2)",
        )
        .bind(tenant_id)
        .bind(lead_ids)
        .fetch_all(&mut *tx)
        .await
        .map_err(|_| ApiError::DatabaseUnavailable)?;

        tx.commit().await.map_err(|_| ApiError::DatabaseUnavailable)?;

        for r in rows {
            map.insert(r.lead_id, (r.masked_phone, r.masked_email));
        }
        Ok(map)
    }

    fn map_lead(
        row: LeadRow,
        pii: Option<(Option<String>, Option<String>)>,
    ) -> Result<MaskedLead, ApiError> {
        let stage = LeadStage::parse(&row.stage).ok_or(ApiError::Config)?;
        let (masked_phone, masked_email) = pii.unwrap_or((None, None));
        Ok(MaskedLead {
            id: row.id,
            tenant_id: row.tenant_id,
            team_id: row.team_id,
            owner_id: row.owner_id,
            display_name: row.display_name,
            programme: row.programme,
            source: row.source,
            stage,
            masked_phone,
            masked_email,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }
}

impl CrmRepository for PgCrmStore {
    fn intake_lead(&self, req: IntakeRequest) -> BoxFuture<'_, Result<MaskedLead, ApiError>> {
        Box::pin(async move {
            req.validate()?;

            let slug = req.tenant_slug.as_deref().unwrap_or(TENANT_SLUG);
            let tenant_id: Uuid = sqlx::query_scalar("SELECT id FROM tenants WHERE slug = $1")
                .bind(slug)
                .fetch_optional(&self.crm_pool)
                .await
                .map_err(|_| ApiError::DatabaseUnavailable)?
                .ok_or(ApiError::NotFound)?;

            let mut tx = self
                .crm_pool
                .begin()
                .await
                .map_err(|_| ApiError::DatabaseUnavailable)?;
            sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
                .bind(tenant_id.to_string())
                .execute(&mut *tx)
                .await
                .map_err(|_| ApiError::DatabaseUnavailable)?;

            // Same-tenant intake transactions make allocation and matching decisions in order.
            sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 20261227))")
                .bind(tenant_id.to_string())
                .execute(&mut *tx)
                .await
                .map_err(|_| ApiError::DatabaseUnavailable)?;

            let counsellor_rows: Vec<CounsellorLoadRow> = sqlx::query_as(
                "SELECT u.id, u.team_id,
                        COUNT(l.id) FILTER (WHERE l.stage NOT IN ('enrolled', 'closed_lost')) AS open_count
                 FROM users u
                 LEFT JOIN leads l ON l.owner_id = u.id AND l.tenant_id = u.tenant_id
                 WHERE u.tenant_id = $1
                   AND u.active = true
                   AND u.role = 'counsellor'
                   AND ($2::uuid IS NULL OR u.team_id = $2)
                 GROUP BY u.id, u.team_id",
            )
            .bind(tenant_id)
            .bind(req.team_id)
            .fetch_all(&mut *tx)
            .await
            .map_err(|_| ApiError::DatabaseUnavailable)?;

            let candidates: Vec<(Uuid, Option<Uuid>, usize)> = counsellor_rows
                .into_iter()
                .map(|r| (r.id, r.team_id, r.open_count.max(0) as usize))
                .collect();
            let (owner_id, team_id) = pick_least_loaded_counsellor(&candidates).ok_or_else(|| {
                ApiError::Validation("no active counsellor available for allocation".to_string())
            })?;

            let lead_id = Uuid::new_v4();
            let now = Utc::now();
            let row: LeadRow = sqlx::query_as(
                "INSERT INTO leads (id, tenant_id, team_id, owner_id, display_name, programme, source, stage, created_at, updated_at)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, 'new', $8, $8)
                 RETURNING id, tenant_id, team_id, owner_id, display_name, programme, source, stage, created_at, updated_at",
            )
            .bind(lead_id)
            .bind(tenant_id)
            .bind(team_id)
            .bind(owner_id)
            .bind(req.display_name.trim())
            .bind(req.programme.trim())
            .bind(req.source.trim())
            .bind(now)
            .fetch_one(&mut *tx)
            .await
            .map_err(|_| ApiError::DatabaseUnavailable)?;

            for ch in &req.consent_channels {
                sqlx::query(
                    "INSERT INTO consent (id, tenant_id, lead_id, purpose, channel, status, captured_at)
                     VALUES ($1, $2, $3, 'admissions_counselling', $4, 'granted', $5)
                     ON CONFLICT (lead_id, purpose, channel) DO NOTHING",
                )
                .bind(Uuid::new_v4())
                .bind(tenant_id)
                .bind(lead_id)
                .bind(ch.as_str())
                .bind(now)
                .execute(&mut *tx)
                .await
                .map_err(|_| ApiError::DatabaseUnavailable)?;
            }

            let sealed = self
                .vault
                .seal_contact(tenant_id, lead_id, req.phone.as_deref(), req.email.as_deref())
                .map_err(|e| ApiError::Validation(e.to_string()))?;
            let duplicate_review_pending: bool =
                sqlx::query_scalar("SELECT public.intake_contact_matches($1, $2)")
                    .bind(tenant_id)
                    .bind(&sealed.match_tokens)
                    .fetch_one(&mut *tx)
                    .await
                    .map_err(|_| ApiError::DatabaseUnavailable)?;
            if duplicate_review_pending {
                sqlx::query("UPDATE leads SET duplicate_review_pending = true WHERE id = $1 AND tenant_id = $2")
                    .bind(lead_id)
                    .bind(tenant_id)
                    .execute(&mut *tx)
                    .await
                    .map_err(|_| ApiError::DatabaseUnavailable)?;
            }

            let tokens_json =
                serde_json::to_value(&sealed.match_tokens).map_err(|_| ApiError::Config)?;

            // The vault-owned function can insert this contact inside the CRM transaction.
            sqlx::query(
                "SELECT public.store_intake_contact($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
            )
            .bind(lead_id)
            .bind(tenant_id)
            .bind(sealed.encrypted_phone)
            .bind(sealed.phone_nonce)
            .bind(&sealed.masked_phone)
            .bind(sealed.encrypted_email)
            .bind(sealed.email_nonce)
            .bind(&sealed.masked_email)
            .bind(tokens_json)
            .bind(sealed.key_version)
            .bind(now)
            .execute(&mut *tx)
            .await
            .map_err(|_| ApiError::DatabaseUnavailable)?;

            tx.commit().await.map_err(|_| ApiError::DatabaseUnavailable)?;

            Self::map_lead(row, Some((sealed.masked_phone, sealed.masked_email)))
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
                    LeadStage::parse(raw)
                        .ok_or_else(|| {
                            ApiError::Validation(format!("invalid stage filter '{raw}'"))
                        })?
                        .as_str()
                        .to_string(),
                ),
                _ => None,
            };

            let mut tx = self
                .crm_pool
                .begin()
                .await
                .map_err(|_| ApiError::DatabaseUnavailable)?;
            sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
                .bind(actor.tenant_id.to_string())
                .execute(&mut *tx)
                .await
                .map_err(|_| ApiError::DatabaseUnavailable)?;

            let (total_in_scope, rows): (i64, Vec<LeadRow>) = match actor.role {
                Role::Manager => {
                    let count: i64 = sqlx::query_scalar(
                        "SELECT COUNT(*) FROM leads
                         WHERE tenant_id = $1 AND ($2::text IS NULL OR stage = $2)",
                    )
                    .bind(actor.tenant_id)
                    .bind(&stage_filter)
                    .fetch_one(&mut *tx)
                    .await
                    .map_err(|_| ApiError::DatabaseUnavailable)?;

                    let rows = sqlx::query_as(
                        "SELECT id, tenant_id, team_id, owner_id, display_name, programme, source, stage, created_at, updated_at
                         FROM leads
                         WHERE tenant_id = $1 AND ($2::text IS NULL OR stage = $2)
                         ORDER BY created_at DESC, id ASC
                         LIMIT $3 OFFSET $4",
                    )
                    .bind(actor.tenant_id)
                    .bind(&stage_filter)
                    .bind(limit as i64)
                    .bind(offset as i64)
                    .fetch_all(&mut *tx)
                    .await
                    .map_err(|_| ApiError::DatabaseUnavailable)?;
                    (count, rows)
                }
                Role::TeamLead => {
                    let Some(team_id) = actor.team_id else {
                        return Ok(LeadsListResponse {
                            items: vec![],
                            limit,
                            offset,
                            total_in_scope: 0,
                        });
                    };
                    let count: i64 = sqlx::query_scalar(
                        "SELECT COUNT(*) FROM leads
                         WHERE tenant_id = $1 AND team_id = $2 AND ($3::text IS NULL OR stage = $3)",
                    )
                    .bind(actor.tenant_id)
                    .bind(team_id)
                    .bind(&stage_filter)
                    .fetch_one(&mut *tx)
                    .await
                    .map_err(|_| ApiError::DatabaseUnavailable)?;

                    let rows = sqlx::query_as(
                        "SELECT id, tenant_id, team_id, owner_id, display_name, programme, source, stage, created_at, updated_at
                         FROM leads
                         WHERE tenant_id = $1 AND team_id = $2 AND ($3::text IS NULL OR stage = $3)
                         ORDER BY created_at DESC, id ASC
                         LIMIT $4 OFFSET $5",
                    )
                    .bind(actor.tenant_id)
                    .bind(team_id)
                    .bind(&stage_filter)
                    .bind(limit as i64)
                    .bind(offset as i64)
                    .fetch_all(&mut *tx)
                    .await
                    .map_err(|_| ApiError::DatabaseUnavailable)?;
                    (count, rows)
                }
                Role::Counsellor => {
                    let count: i64 = sqlx::query_scalar(
                        "SELECT COUNT(*) FROM leads
                         WHERE tenant_id = $1 AND owner_id = $2 AND ($3::text IS NULL OR stage = $3)",
                    )
                    .bind(actor.tenant_id)
                    .bind(actor.user_id)
                    .bind(&stage_filter)
                    .fetch_one(&mut *tx)
                    .await
                    .map_err(|_| ApiError::DatabaseUnavailable)?;

                    let rows = sqlx::query_as(
                        "SELECT id, tenant_id, team_id, owner_id, display_name, programme, source, stage, created_at, updated_at
                         FROM leads
                         WHERE tenant_id = $1 AND owner_id = $2 AND ($3::text IS NULL OR stage = $3)
                         ORDER BY created_at DESC, id ASC
                         LIMIT $4 OFFSET $5",
                    )
                    .bind(actor.tenant_id)
                    .bind(actor.user_id)
                    .bind(&stage_filter)
                    .bind(limit as i64)
                    .bind(offset as i64)
                    .fetch_all(&mut *tx)
                    .await
                    .map_err(|_| ApiError::DatabaseUnavailable)?;
                    (count, rows)
                }
            };

            tx.commit().await.map_err(|_| ApiError::DatabaseUnavailable)?;

            let ids: Vec<Uuid> = rows.iter().map(|r| r.id).collect();
            let mut pii_map = self.fetch_masked_pii_map(actor.tenant_id, &ids).await?;
            let items = rows
                .into_iter()
                .map(|r| {
                    let pii = pii_map.remove(&r.id);
                    Self::map_lead(r, pii)
                })
                .collect::<Result<Vec<_>, _>>()?;

            Ok(LeadsListResponse {
                items,
                limit,
                offset,
                total_in_scope: total_in_scope.max(0) as usize,
            })
        })
    }

    fn list_counsellors<'a>(
        &'a self,
        actor: &'a ActorContext,
        query: CounsellorsQuery,
    ) -> BoxFuture<'a, Result<CounsellorsListResponse, ApiError>> {
        Box::pin(async move {
            let team_id = counsellor_list_team(actor, query.team_id)?;
            let mut tx = self
                .crm_pool
                .begin()
                .await
                .map_err(|_| ApiError::DatabaseUnavailable)?;
            sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
                .bind(actor.tenant_id.to_string())
                .execute(&mut *tx)
                .await
                .map_err(|_| ApiError::DatabaseUnavailable)?;

            let rows: Vec<(Uuid, String, Option<Uuid>)> = sqlx::query_as(
                "SELECT id, display_name, team_id
                 FROM users
                 WHERE tenant_id = $1 AND role = 'counsellor' AND active = true
                   AND ($2::uuid IS NULL OR team_id = $2)
                 ORDER BY display_name ASC, id ASC
                 LIMIT 50",
            )
            .bind(actor.tenant_id)
            .bind(team_id)
            .fetch_all(&mut *tx)
            .await
            .map_err(|_| ApiError::DatabaseUnavailable)?;
            tx.commit()
                .await
                .map_err(|_| ApiError::DatabaseUnavailable)?;

            Ok(CounsellorsListResponse {
                items: rows
                    .into_iter()
                    .map(|(id, display_name, team_id)| CounsellorSummary {
                        id,
                        display_name,
                        team_id,
                    })
                    .collect(),
            })
        })
    }

    fn manager_analytics<'a>(
        &'a self,
        actor: &'a ActorContext,
    ) -> BoxFuture<'a, Result<ManagerAnalyticsResponse, ApiError>> {
        Box::pin(async move {
            require_manager(actor)?;
            let mut tx = self
                .crm_pool
                .begin()
                .await
                .map_err(|_| ApiError::DatabaseUnavailable)?;
            sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
                .bind(actor.tenant_id.to_string())
                .execute(&mut *tx)
                .await
                .map_err(|_| ApiError::DatabaseUnavailable)?;

            let total_leads: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM leads WHERE tenant_id = $1",
            )
            .bind(actor.tenant_id)
            .fetch_one(&mut *tx)
            .await
            .map_err(|_| ApiError::DatabaseUnavailable)?;
            let rows: Vec<(String, i64)> = sqlx::query_as(
                "SELECT stage, COUNT(*)::bigint
                 FROM leads WHERE tenant_id = $1 GROUP BY stage",
            )
            .bind(actor.tenant_id)
            .fetch_all(&mut *tx)
            .await
            .map_err(|_| ApiError::DatabaseUnavailable)?;
            tx.commit()
                .await
                .map_err(|_| ApiError::DatabaseUnavailable)?;

            let mut counts = std::collections::HashMap::new();
            for (raw_stage, count) in rows {
                let stage = LeadStage::parse(&raw_stage).ok_or(ApiError::Config)?;
                counts.insert(stage, count);
            }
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
                total_leads,
                stage_counts: stages
                    .into_iter()
                    .map(|stage| StageCount {
                        stage,
                        count: counts.get(&stage).copied().unwrap_or(0),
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
            let mut tx = self
                .crm_pool
                .begin()
                .await
                .map_err(|_| ApiError::DatabaseUnavailable)?;
            sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
                .bind(actor.tenant_id.to_string())
                .execute(&mut *tx)
                .await
                .map_err(|_| ApiError::DatabaseUnavailable)?;

            let row: LeadRow = sqlx::query_as(
                "SELECT id, tenant_id, team_id, owner_id, display_name, programme, source, stage, created_at, updated_at
                 FROM leads WHERE id = $1",
            )
            .bind(lead_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|_| ApiError::DatabaseUnavailable)?
            .ok_or(ApiError::NotFound)?;

            can_access_lead(actor, row.tenant_id, row.team_id, row.owner_id)?;

            let duplicate_review_pending = if actor.role == Role::Manager {
                Some(
                    sqlx::query_scalar::<_, bool>("SELECT duplicate_review_pending FROM leads WHERE id = $1")
                        .bind(lead_id)
                        .fetch_one(&mut *tx)
                        .await
                        .map_err(|_| ApiError::DatabaseUnavailable)?,
                )
            } else {
                None
            };

            let task_rows: Vec<TaskRow> = sqlx::query_as(
                "SELECT id, title, status, due_at
                 FROM tasks
                 WHERE lead_id = $1 AND status = 'open'
                 ORDER BY due_at ASC",
            )
            .bind(lead_id)
            .fetch_all(&mut *tx)
            .await
            .map_err(|_| ApiError::DatabaseUnavailable)?;

            tx.commit().await.map_err(|_| ApiError::DatabaseUnavailable)?;

            let mut pii_map = self
                .fetch_masked_pii_map(actor.tenant_id, &[lead_id])
                .await?;
            let lead = Self::map_lead(row, pii_map.remove(&lead_id))?;
            let open_tasks = task_rows
                .into_iter()
                .map(|t| TaskSummary {
                    id: t.id,
                    title: t.title,
                    status: t.status,
                    due_at: t.due_at,
                })
                .collect();

            Ok(LeadDetailResponse {
                lead,
                open_tasks,
                duplicate_review_pending,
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
            let mut tx = self
                .crm_pool
                .begin()
                .await
                .map_err(|_| ApiError::DatabaseUnavailable)?;
            sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
                .bind(actor.tenant_id.to_string())
                .execute(&mut *tx)
                .await
                .map_err(|_| ApiError::DatabaseUnavailable)?;

            let result = sqlx::query(
                "UPDATE leads SET duplicate_review_pending = false WHERE id = $1 AND tenant_id = $2",
            )
            .bind(lead_id)
            .bind(actor.tenant_id)
            .execute(&mut *tx)
            .await
            .map_err(|_| ApiError::DatabaseUnavailable)?;
            if result.rows_affected() == 0 {
                return Err(ApiError::NotFound);
            }
            tx.commit().await.map_err(|_| ApiError::DatabaseUnavailable)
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
            let mut tx = self
                .crm_pool
                .begin()
                .await
                .map_err(|_| ApiError::DatabaseUnavailable)?;
            sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
                .bind(actor.tenant_id.to_string())
                .execute(&mut *tx)
                .await
                .map_err(|_| ApiError::DatabaseUnavailable)?;

            let lead: LeadRow = sqlx::query_as(
                "SELECT id, tenant_id, team_id, owner_id, display_name, programme, source, stage, created_at, updated_at
                 FROM leads WHERE id = $1 FOR UPDATE",
            )
            .bind(lead_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|_| ApiError::DatabaseUnavailable)?
            .ok_or(ApiError::NotFound)?;
            can_access_lead(actor, lead.tenant_id, lead.team_id, lead.owner_id)?;
            let owner_id = lead.owner_id.ok_or_else(|| {
                ApiError::Validation("lead must have an owner before scheduling a task".to_string())
            })?;

            let row: TaskRow = sqlx::query_as(
                "INSERT INTO tasks (tenant_id, lead_id, owner_id, title, due_at, status)
                 VALUES ($1, $2, $3, $4, $5, 'open')
                 RETURNING id, title, status, due_at",
            )
            .bind(actor.tenant_id)
            .bind(lead_id)
            .bind(owner_id)
            .bind(req.title.trim())
            .bind(req.due_at)
            .fetch_one(&mut *tx)
            .await
            .map_err(|_| ApiError::DatabaseUnavailable)?;
            tx.commit().await.map_err(|_| ApiError::DatabaseUnavailable)?;

            Ok(TaskSummary {
                id: row.id,
                title: row.title,
                status: row.status,
                due_at: row.due_at,
            })
        })
    }

    fn complete_task<'a>(
        &'a self,
        actor: &'a ActorContext,
        lead_id: Uuid,
        task_id: Uuid,
    ) -> BoxFuture<'a, Result<(), ApiError>> {
        Box::pin(async move {
            let mut tx = self
                .crm_pool
                .begin()
                .await
                .map_err(|_| ApiError::DatabaseUnavailable)?;
            sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
                .bind(actor.tenant_id.to_string())
                .execute(&mut *tx)
                .await
                .map_err(|_| ApiError::DatabaseUnavailable)?;

            let lead: LeadRow = sqlx::query_as(
                "SELECT id, tenant_id, team_id, owner_id, display_name, programme, source, stage, created_at, updated_at
                 FROM leads WHERE id = $1 FOR UPDATE",
            )
            .bind(lead_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|_| ApiError::DatabaseUnavailable)?
            .ok_or(ApiError::NotFound)?;
            can_access_lead(actor, lead.tenant_id, lead.team_id, lead.owner_id)?;

            let status: String = sqlx::query_scalar(
                "SELECT status FROM tasks WHERE id = $1 AND lead_id = $2 AND tenant_id = $3 FOR UPDATE",
            )
            .bind(task_id)
            .bind(lead_id)
            .bind(actor.tenant_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|_| ApiError::DatabaseUnavailable)?
            .ok_or(ApiError::NotFound)?;
            match status.as_str() {
                "open" => {
                    sqlx::query(
                        "UPDATE tasks SET status = 'completed', completed_at = now() WHERE id = $1",
                    )
                    .bind(task_id)
                    .execute(&mut *tx)
                    .await
                    .map_err(|_| ApiError::DatabaseUnavailable)?;
                }
                "completed" => {}
                _ => {
                    return Err(ApiError::InvalidTransition(
                        "cancelled task cannot be completed".to_string(),
                    ));
                }
            }
            tx.commit().await.map_err(|_| ApiError::DatabaseUnavailable)?;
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
            let mut tx = self
                .crm_pool
                .begin()
                .await
                .map_err(|_| ApiError::DatabaseUnavailable)?;
            sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
                .bind(actor.tenant_id.to_string())
                .execute(&mut *tx)
                .await
                .map_err(|_| ApiError::DatabaseUnavailable)?;

            let existing: LeadRow = sqlx::query_as(
                "SELECT id, tenant_id, team_id, owner_id, display_name, programme, source, stage, created_at, updated_at
                 FROM leads WHERE id = $1 FOR UPDATE",
            )
            .bind(lead_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|_| ApiError::DatabaseUnavailable)?
            .ok_or(ApiError::NotFound)?;

            can_access_lead(actor, existing.tenant_id, existing.team_id, existing.owner_id)?;
            let from_stage = LeadStage::parse(&existing.stage).ok_or(ApiError::Config)?;
            validate_stage_transition(from_stage, req.stage, actor.role)?;

            let updated: LeadRow = sqlx::query_as(
                "UPDATE leads SET stage = $2, updated_at = now()
                 WHERE id = $1
                 RETURNING id, tenant_id, team_id, owner_id, display_name, programme, source, stage, created_at, updated_at",
            )
            .bind(lead_id)
            .bind(req.stage.as_str())
            .fetch_one(&mut *tx)
            .await
            .map_err(|_| ApiError::DatabaseUnavailable)?;

            tx.commit().await.map_err(|_| ApiError::DatabaseUnavailable)?;

            let mut pii_map = self
                .fetch_masked_pii_map(actor.tenant_id, &[lead_id])
                .await?;
            Self::map_lead(updated, pii_map.remove(&lead_id))
        })
    }

    fn assign_lead<'a>(
        &'a self,
        actor: &'a ActorContext,
        lead_id: Uuid,
        req: AssignLeadRequest,
    ) -> BoxFuture<'a, Result<MaskedLead, ApiError>> {
        Box::pin(async move {
            let mut tx = self
                .crm_pool
                .begin()
                .await
                .map_err(|_| ApiError::DatabaseUnavailable)?;
            sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
                .bind(actor.tenant_id.to_string())
                .execute(&mut *tx)
                .await
                .map_err(|_| ApiError::DatabaseUnavailable)?;

            let target_user: UserScopeRow = sqlx::query_as(
                "SELECT tenant_id, team_id, active, role FROM users WHERE id = $1",
            )
            .bind(req.owner_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|_| ApiError::DatabaseUnavailable)?
            .ok_or_else(|| ApiError::Validation("target owner user not found".to_string()))?;

            let existing: LeadRow = sqlx::query_as(
                "SELECT id, tenant_id, team_id, owner_id, display_name, programme, source, stage, created_at, updated_at
                 FROM leads WHERE id = $1 FOR UPDATE",
            )
            .bind(lead_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|_| ApiError::DatabaseUnavailable)?
            .ok_or(ApiError::NotFound)?;

            can_assign_lead(
                actor,
                existing.tenant_id,
                existing.team_id,
                target_user.tenant_id,
                target_user.team_id,
                target_user.active,
                Role::parse(&target_user.role).ok_or(ApiError::Config)?,
            )?;

            let updated: LeadRow = sqlx::query_as(
                "UPDATE leads SET owner_id = $2, team_id = $3, updated_at = now()
                 WHERE id = $1
                 RETURNING id, tenant_id, team_id, owner_id, display_name, programme, source, stage, created_at, updated_at",
            )
            .bind(lead_id)
            .bind(req.owner_id)
            .bind(target_user.team_id)
            .fetch_one(&mut *tx)
            .await
            .map_err(|_| ApiError::DatabaseUnavailable)?;

            sqlx::query(
                "UPDATE tasks SET owner_id = $2 WHERE lead_id = $1 AND tenant_id = $3 AND status = 'open'",
            )
            .bind(lead_id)
            .bind(req.owner_id)
            .bind(actor.tenant_id)
            .execute(&mut *tx)
            .await
            .map_err(|_| ApiError::DatabaseUnavailable)?;
            tx.commit().await.map_err(|_| ApiError::DatabaseUnavailable)?;

            let mut pii_map = self
                .fetch_masked_pii_map(actor.tenant_id, &[lead_id])
                .await?;
            Self::map_lead(updated, pii_map.remove(&lead_id))
        })
    }
}
