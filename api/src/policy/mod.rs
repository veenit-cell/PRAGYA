//! Typed Rust authorization and role-scoping policy.
//!
//! Phase 2 enforces role, ownership, and team scoping plus bounded list pagination.
//! Phase 3 adds session/mTLS device enrollment and approved-network verification.

use axum::{
    extract::FromRequestParts,
    http::{request::Parts, HeaderMap},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{error::ApiError, AppState};

pub const DEFAULT_PAGE_LIMIT: u32 = 20;
pub const MAX_PAGE_LIMIT: u32 = 50;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Counsellor,
    TeamLead,
    Manager,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Role::Counsellor => "counsellor",
            Role::TeamLead => "team_lead",
            Role::Manager => "manager",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "counsellor" => Some(Role::Counsellor),
            "team_lead" => Some(Role::TeamLead),
            "manager" => Some(Role::Manager),
            _ => None,
        }
    }
}

/// Authenticated staff actor context.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActorContext {
    pub tenant_id: Uuid,
    pub user_id: Uuid,
    pub team_id: Option<Uuid>,
    pub role: Role,
}

/// Validates bounded pagination parameters (anti-bulk-export control).
pub fn validate_pagination(limit: Option<u32>, offset: Option<u32>) -> Result<(u32, u32), ApiError> {
    let limit = limit.unwrap_or(DEFAULT_PAGE_LIMIT);
    if limit == 0 || limit > MAX_PAGE_LIMIT {
        return Err(ApiError::Validation(format!(
            "limit must be between 1 and {MAX_PAGE_LIMIT}"
        )));
    }
    let offset = offset.unwrap_or(0);
    Ok((limit, offset))
}

/// Policy check for viewing or advancing a lead's stage.
pub fn can_access_lead(
    actor: &ActorContext,
    lead_tenant_id: Uuid,
    lead_team_id: Option<Uuid>,
    lead_owner_id: Option<Uuid>,
) -> Result<(), ApiError> {
    if actor.tenant_id != lead_tenant_id {
        return Err(ApiError::NotFound);
    }
    match actor.role {
        Role::Manager => Ok(()),
        Role::TeamLead => {
            if actor.team_id.is_some() && actor.team_id == lead_team_id {
                Ok(())
            } else {
                Err(ApiError::Forbidden("lead is outside your team scope"))
            }
        }
        Role::Counsellor => {
            if lead_owner_id == Some(actor.user_id) {
                Ok(())
            } else {
                Err(ApiError::Forbidden("lead is not assigned to you"))
            }
        }
    }
}

/// Policy check for reassigning a lead (`POST /leads/{id}/assign`).
pub fn can_assign_lead(
    actor: &ActorContext,
    lead_tenant_id: Uuid,
    lead_team_id: Option<Uuid>,
    target_user_tenant_id: Uuid,
    target_user_team_id: Option<Uuid>,
    target_user_active: bool,
    target_user_role: Role,
) -> Result<(), ApiError> {
    if actor.tenant_id != lead_tenant_id || actor.tenant_id != target_user_tenant_id {
        return Err(ApiError::NotFound);
    }
    if !target_user_active {
        return Err(ApiError::Validation(
            "target owner must be an active staff user".to_string(),
        ));
    }
    if target_user_role != Role::Counsellor {
        return Err(ApiError::Validation(
            "target owner must be a counsellor".to_string(),
        ));
    }
    match actor.role {
        Role::Counsellor => Err(ApiError::Forbidden(
            "counsellors cannot reassign leads",
        )),
        Role::TeamLead => {
            let same_lead_team = actor.team_id.is_some() && actor.team_id == lead_team_id;
            let same_target_team = actor.team_id.is_some() && actor.team_id == target_user_team_id;
            if same_lead_team && same_target_team {
                Ok(())
            } else {
                Err(ApiError::Forbidden(
                    "team leads may only assign leads within their own team",
                ))
            }
        }
        Role::Manager => Ok(()),
    }
}

pub fn require_duplicate_reviewer(actor: &ActorContext) -> Result<(), ApiError> {
    if actor.role == Role::Manager {
        Ok(())
    } else {
        Err(ApiError::Forbidden("duplicate review requires manager access"))
    }
}

impl FromRequestParts<AppState> for ActorContext {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        if !state.allow_dev_actor_headers {
            // Deny by default until Phase 3 verified session + mTLS device auth is wired.
            return Err(ApiError::Unauthorized);
        }
        extract_dev_actor(&parts.headers)
    }
}

/// Extracts explicit dev/test actor headers ONLY when `PRAGYA_DEV_CONTEXT=true`.
fn extract_dev_actor(headers: &HeaderMap) -> Result<ActorContext, ApiError> {
    let parse_uuid = |name: &str| -> Result<Uuid, ApiError> {
        let raw = headers
            .get(name)
            .and_then(|v| v.to_str().ok())
            .ok_or(ApiError::Unauthorized)?;
        Uuid::parse_str(raw.trim()).map_err(|_| ApiError::Unauthorized)
    };

    let tenant_id = parse_uuid("x-pragya-dev-tenant")?;
    let user_id = parse_uuid("x-pragya-dev-user")?;
    let team_id = match headers.get("x-pragya-dev-team").and_then(|v| v.to_str().ok()) {
        Some(raw) if !raw.trim().is_empty() => {
            Some(Uuid::parse_str(raw.trim()).map_err(|_| ApiError::Unauthorized)?)
        }
        _ => None,
    };
    let role_raw = headers
        .get("x-pragya-dev-role")
        .and_then(|v| v.to_str().ok())
        .ok_or(ApiError::Unauthorized)?;
    let role = Role::parse(role_raw).ok_or(ApiError::Unauthorized)?;

    Ok(ActorContext {
        tenant_id,
        user_id,
        team_id,
        role,
    })
}

#[cfg(test)]
mod assignment_tests {
    use super::*;

    #[test]
    fn only_active_counsellors_can_own_reassigned_leads() {
        let tenant = Uuid::new_v4();
        let team = Uuid::new_v4();
        let manager = ActorContext {
            tenant_id: tenant,
            user_id: Uuid::new_v4(),
            team_id: None,
            role: Role::Manager,
        };
        let check = |role, active| {
            can_assign_lead(&manager, tenant, Some(team), tenant, Some(team), active, role)
        };
        assert!(check(Role::Counsellor, true).is_ok());
        assert!(check(Role::Manager, true).is_err());
        assert!(check(Role::TeamLead, true).is_err());
        assert!(check(Role::Counsellor, false).is_err());
    }
}
