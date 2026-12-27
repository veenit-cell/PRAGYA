//! Typed Rust authorization and role-scoping policy.
//!
//! Phase 2 enforces role, ownership, and team scoping plus bounded list pagination.
//! Phase 3 adds session/mTLS device enrollment and approved-network verification.

use axum::{
    extract::FromRequestParts,
    http::{request::Parts, HeaderMap, Method},
};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{
    auth::{
        constant_time_eq, extract_cookie, verify_csrf_token, verify_session_token, CSRF_COOKIE_NAME,
        DEVICE_COOKIE_NAME, SESSION_COOKIE_NAME,
    },
    error::ApiError,
    AppState,
};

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
    /// Present only for an authenticated, persisted browser session.
    pub session_id: Option<Uuid>,
    /// Keyed, non-reversible fingerprint of the trusted client IP and enrolled device.
    /// Used only for staff-session telemetry; never returned to the browser.
    pub device_ip_fingerprint: Option<String>,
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

/// Team leads can list counsellors in their own team; managers can list tenant staff.
pub fn counsellor_list_team(
    actor: &ActorContext,
    requested_team_id: Option<Uuid>,
) -> Result<Option<Uuid>, ApiError> {
    match actor.role {
        Role::Manager => Ok(requested_team_id),
        Role::TeamLead => match actor.team_id {
            Some(team_id) if requested_team_id.is_none() || requested_team_id == Some(team_id) => {
                Ok(Some(team_id))
            }
            Some(_) => Err(ApiError::Forbidden("counsellor list is outside your team scope")),
            None => Err(ApiError::Forbidden("team lead has no team scope")),
        },
        Role::Counsellor => Err(ApiError::Forbidden("counsellor list requires team lead or manager access")),
    }
}

pub fn require_manager(actor: &ActorContext) -> Result<(), ApiError> {
    if actor.role == Role::Manager {
        Ok(())
    } else {
        Err(ApiError::Forbidden("manager access required"))
    }
}

fn telemetry_fingerprint(
    tenant_id: Uuid,
    session_id: Uuid,
    source_ip: std::net::IpAddr,
    device_fingerprint: &str,
    key: &[u8; 32],
) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("HMAC accepts a 32-byte key");
    mac.update(format!("pragya-device-ip-v1:{tenant_id}:{session_id}:{source_ip}:{device_fingerprint}").as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

impl FromRequestParts<AppState> for ActorContext {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        if let Some(token) = extract_cookie(&parts.headers, SESSION_COOKIE_NAME) {
            let (tenant_id, session_id) = verify_session_token(&token, &state.session_signing_key)
                .ok_or(ApiError::Unauthorized)?;
            let source_ip = crate::routes::auth::approved_source_ip(&parts.headers)?;

            let is_mutating = !matches!(parts.method, Method::GET | Method::HEAD);
            if is_mutating {
                let csrf_cookie = extract_cookie(&parts.headers, CSRF_COOKIE_NAME)
                    .ok_or(ApiError::Forbidden("CSRF token required"))?;
                let csrf_header = parts
                    .headers
                    .get("x-csrf-token")
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or("");
                if !constant_time_eq(&csrf_cookie, csrf_header)
                    || !verify_csrf_token(
                        &csrf_cookie,
                        tenant_id,
                        session_id,
                        &state.session_signing_key,
                    )
                {
                    return Err(ApiError::Forbidden("invalid CSRF token"));
                }
            }

            let pool = state.db.as_ref().ok_or(ApiError::Unauthorized)?;
            let device_token = extract_cookie(&parts.headers, DEVICE_COOKIE_NAME)
                .ok_or(ApiError::Unauthorized)?;
            let device_fingerprint = hex::encode(Sha256::digest(device_token.as_bytes()));
            let device_ip_fingerprint = telemetry_fingerprint(
                tenant_id, session_id, source_ip, &device_fingerprint, &state.session_signing_key,
            );
            let mut tx = pool
                .begin()
                .await
                .map_err(|_| ApiError::DatabaseUnavailable)?;

            sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
                .bind(tenant_id.to_string())
                .execute(&mut *tx)
                .await
                .map_err(|_| ApiError::DatabaseUnavailable)?;

            let row = sqlx::query_as::<_, (Uuid, Uuid, Option<Uuid>, String)>(
                "SELECT s.tenant_id, u.id, u.team_id, u.role
                 FROM sessions s
                 JOIN users u ON u.id = s.user_id AND u.tenant_id = s.tenant_id
                 JOIN devices d ON d.id = s.device_id AND d.tenant_id = s.tenant_id
                 WHERE s.id = $1
                   AND s.tenant_id = $2
                   AND s.revoked_at IS NULL
                   AND s.expiry > now()
                   AND u.active = true
                   AND d.status = 'enrolled'
                   AND d.revoked_at IS NULL
                   AND d.certificate_fingerprint = $3
                 LIMIT 1",
            )
            .bind(session_id)
            .bind(tenant_id)
            .bind(format!("sha256:{device_fingerprint}"))
            .fetch_optional(&mut *tx)
            .await
            .map_err(|_| ApiError::DatabaseUnavailable)?;

            let Some((tenant_id, user_id, team_id, role_raw)) = row else {
                return Err(ApiError::Unauthorized);
            };
            let role = Role::parse(&role_raw).ok_or(ApiError::Unauthorized)?;
            tx.commit()
                .await
                .map_err(|_| ApiError::DatabaseUnavailable)?;
            return Ok(ActorContext {
                tenant_id,
                user_id,
                team_id,
                role,
                session_id: Some(session_id),
                device_ip_fingerprint: Some(device_ip_fingerprint),
            });
        }

        if !state.allow_dev_actor_headers {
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
        session_id: None,
        device_ip_fingerprint: None,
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
            session_id: None,
            device_ip_fingerprint: None,
        };
        let check = |role, active| {
            can_assign_lead(&manager, tenant, Some(team), tenant, Some(team), active, role)
        };
        assert!(check(Role::Counsellor, true).is_ok());
        assert!(check(Role::Manager, true).is_err());
        assert!(check(Role::TeamLead, true).is_err());
        assert!(check(Role::Counsellor, false).is_err());
    }

    #[test]
    fn counsellor_directory_is_team_and_role_scoped() {
        let team = Uuid::new_v4();
        let other_team = Uuid::new_v4();
        let team_lead = ActorContext {
            tenant_id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            team_id: Some(team),
            role: Role::TeamLead,
            session_id: None,
            device_ip_fingerprint: None,
        };
        assert_eq!(counsellor_list_team(&team_lead, None).unwrap(), Some(team));
        assert_eq!(counsellor_list_team(&team_lead, Some(team)).unwrap(), Some(team));
        assert!(counsellor_list_team(&team_lead, Some(other_team)).is_err());

        let manager = ActorContext {
            role: Role::Manager,
            session_id: None,
            device_ip_fingerprint: None,
            team_id: None,
            ..team_lead.clone()
        };
        assert_eq!(counsellor_list_team(&manager, None).unwrap(), None);
        assert_eq!(
            counsellor_list_team(&manager, Some(other_team)).unwrap(),
            Some(other_team)
        );

        let counsellor = ActorContext {
            role: Role::Counsellor,
            session_id: None,
            ..team_lead
        };
        assert!(counsellor_list_team(&counsellor, None).is_err());
    }

    #[test]
    fn manager_analytics_requires_manager_role() {
        let tenant = Uuid::new_v4();
        let manager = ActorContext {
            tenant_id: tenant,
            user_id: Uuid::new_v4(),
            team_id: None,
            role: Role::Manager,
            session_id: None,
            device_ip_fingerprint: None,
        };
        let team_lead = ActorContext {
            role: Role::TeamLead,
            session_id: None,
            device_ip_fingerprint: None,
            team_id: Some(Uuid::new_v4()),
            ..manager.clone()
        };
        assert!(require_manager(&manager).is_ok());
        assert!(require_manager(&team_lead).is_err());
    }
}
