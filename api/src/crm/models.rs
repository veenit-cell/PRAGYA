use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::ApiError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LeadStage {
    New,
    Contacted,
    Qualified,
    CounsellingScheduled,
    ApplicationStarted,
    Enrolled,
    ClosedLost,
}

impl LeadStage {
    pub fn as_str(self) -> &'static str {
        match self {
            LeadStage::New => "new",
            LeadStage::Contacted => "contacted",
            LeadStage::Qualified => "qualified",
            LeadStage::CounsellingScheduled => "counselling_scheduled",
            LeadStage::ApplicationStarted => "application_started",
            LeadStage::Enrolled => "enrolled",
            LeadStage::ClosedLost => "closed_lost",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "new" => Some(LeadStage::New),
            "contacted" => Some(LeadStage::Contacted),
            "qualified" => Some(LeadStage::Qualified),
            "counselling_scheduled" => Some(LeadStage::CounsellingScheduled),
            "application_started" => Some(LeadStage::ApplicationStarted),
            "enrolled" => Some(LeadStage::Enrolled),
            "closed_lost" => Some(LeadStage::ClosedLost),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Channel {
    Call,
    Whatsapp,
    Sms,
    Email,
    WebChat,
    Video,
    WalkIn,
}

impl Channel {
    pub fn as_str(self) -> &'static str {
        match self {
            Channel::Call => "call",
            Channel::Whatsapp => "whatsapp",
            Channel::Sms => "sms",
            Channel::Email => "email",
            Channel::WebChat => "web_chat",
            Channel::Video => "video",
            Channel::WalkIn => "walk_in",
        }
    }
}

/// Public restricted intake payload (`POST /intake`).
#[derive(Clone, Debug, Deserialize)]
pub struct IntakeRequest {
    pub tenant_slug: Option<String>,
    pub display_name: String,
    pub programme: String,
    pub source: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub team_id: Option<Uuid>,
    #[serde(default)]
    pub consent_channels: Vec<Channel>,
}

impl IntakeRequest {
    pub fn validate(&self) -> Result<(), ApiError> {
        let name = self.display_name.trim();
        if name.is_empty() || name.len() > 120 {
            return Err(ApiError::Validation(
                "display_name must be 1..=120 characters".to_string(),
            ));
        }
        let programme = self.programme.trim();
        if programme.is_empty() || programme.len() > 120 {
            return Err(ApiError::Validation(
                "programme must be 1..=120 characters".to_string(),
            ));
        }
        let source = self.source.trim();
        if source.is_empty() || source.len() > 80 {
            return Err(ApiError::Validation(
                "source must be 1..=80 characters".to_string(),
            ));
        }

        let has_phone = self.phone.as_deref().is_some_and(|p| !p.trim().is_empty());
        let has_email = self.email.as_deref().is_some_and(|e| !e.trim().is_empty());
        if !has_phone && !has_email {
            return Err(ApiError::Validation(
                "at least one contact identifier (phone or email) is required".to_string(),
            ));
        }

        if let Some(phone) = self.phone.as_deref().filter(|p| !p.trim().is_empty()) {
            let digits = phone.chars().filter(|c| c.is_ascii_digit()).count();
            let allowed = phone
                .chars()
                .all(|c| c.is_ascii_digit() || matches!(c, '+' | '-' | ' ' | '(' | ')'));
            if !(7..=15).contains(&digits) || !allowed {
                return Err(ApiError::Validation(
                    "phone must contain 7 to 15 digits and phone punctuation only".to_string(),
                ));
            }
        }

        if let Some(email) = self.email.as_deref().filter(|e| !e.trim().is_empty()) {
            let trimmed = email.trim();
            let valid = trimmed.len() <= 254
                && !trimmed.chars().any(char::is_whitespace)
                && trimmed.split('@').count() == 2
                && trimmed.split_once('@').is_some_and(|(local, domain)| {
                    !local.is_empty()
                        && domain.split('.').all(|part| !part.is_empty())
                        && domain.contains('.')
                });
            if !valid {
                return Err(ApiError::Validation(
                    "email must be a valid email address".to_string(),
                ));
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod intake_validation_tests {
    use super::*;

    #[test]
    fn rejects_malformed_contact_before_intake_transaction() {
        let mut req = IntakeRequest {
            tenant_slug: None,
            display_name: "Synthetic Applicant".into(),
            programme: "Synthetic Programme".into(),
            source: "test".into(),
            phone: Some("+91-00000-12345".into()),
            email: Some("applicant@example.invalid".into()),
            team_id: None,
            consent_channels: vec![],
        };
        assert!(req.validate().is_ok());
        req.phone = Some("call-me-1234567890".into());
        assert!(req.validate().is_err());
        req.phone = None;
        req.email = Some("a@@example.invalid".into());
        assert!(req.validate().is_err());
        req.email = Some("a@bad..invalid".into());
        assert!(req.validate().is_err());
    }
}

/// Masked lead record returned to staff routes (`GET /leads`, `GET /leads/{id}`).
/// Raw contact identifiers are never included.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MaskedLead {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub team_id: Option<Uuid>,
    pub owner_id: Option<Uuid>,
    pub display_name: String,
    pub programme: String,
    pub source: String,
    pub stage: LeadStage,
    pub masked_phone: Option<String>,
    pub masked_email: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct CreateTaskRequest {
    pub title: String,
    pub due_at: DateTime<Utc>,
}

impl CreateTaskRequest {
    pub fn validate(&self) -> Result<(), ApiError> {
        if self.title.trim().is_empty() || self.title.trim().len() > 120 {
            return Err(ApiError::Validation(
                "task title must be 1..=120 characters".to_string(),
            ));
        }
        if self.due_at <= Utc::now() {
            return Err(ApiError::Validation(
                "task due_at must be in the future".to_string(),
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct TaskSummary {
    pub id: Uuid,
    pub title: String,
    pub status: String,
    pub due_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize)]
pub struct LeadDetailResponse {
    pub lead: MaskedLead,
    pub open_tasks: Vec<TaskSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duplicate_review_pending: Option<bool>,
}

#[derive(Clone, Debug, Serialize)]
pub struct LeadsListResponse {
    pub items: Vec<MaskedLead>,
    pub limit: u32,
    pub offset: u32,
    pub total_in_scope: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct TimelineEntry {
    pub id: Uuid,
    pub lead_id: Uuid,
    pub channel: String,
    pub direction: String,
    pub status: String,
    pub is_simulated: bool,
    pub redacted_summary: String,
    pub provider_ref: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize)]
pub struct TimelineResponse {
    pub items: Vec<TimelineEntry>,
    pub limit: u32,
    pub offset: u32,
    pub total_in_scope: usize,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ChannelActionRequest {
    pub channel: Channel,
    pub summary: String,
    pub idempotency_key: String,
}

impl ChannelActionRequest {
    pub fn validate(&self) -> Result<(), ApiError> {
        let summary = self.summary.trim();
        if summary.is_empty() || summary.len() > 240 || summary.contains('@') {
            return Err(ApiError::Validation("summary must be a short redacted description".into()));
        }
        let digits = summary.chars().filter(|ch| ch.is_ascii_digit()).count();
        if digits >= 7 || self.idempotency_key.trim().is_empty() || self.idempotency_key.len() > 128 {
            return Err(ApiError::Validation("summary or idempotency_key is invalid".into()));
        }
        Ok(())
    }
}

#[cfg(test)]
mod interaction_contract_tests {
    use super::*;

    #[test]
    fn public_interaction_uses_the_canonical_openapi_fields() {
        let item = TimelineEntry {
            id: Uuid::nil(),
            lead_id: Uuid::nil(),
            channel: "email".into(),
            direction: "outbound".into(),
            status: "simulated_sent".into(),
            is_simulated: true,
            redacted_summary: "Synthetic note".into(),
            provider_ref: None,
            created_at: Utc::now(),
        };
        let value = serde_json::to_value(item).unwrap();
        let object = value.as_object().unwrap();
        for field in [
            "id", "lead_id", "channel", "direction", "status", "is_simulated",
            "redacted_summary", "provider_ref", "created_at",
        ] {
            assert!(object.contains_key(field), "missing {field}");
        }
        assert_eq!(object["is_simulated"], true);
        assert_eq!(object["status"], "simulated_sent");
        assert!(object["provider_ref"].is_null());
        assert!(!object.contains_key("simulated"));
        assert!(!object.contains_key("summary"));
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct CounsellorSummary {
    pub id: Uuid,
    pub display_name: String,
    pub team_id: Option<Uuid>,
}

#[derive(Clone, Debug, Serialize)]
pub struct CounsellorsListResponse {
    pub items: Vec<CounsellorSummary>,
}

#[derive(Clone, Debug, Serialize)]
pub struct StageCount {
    pub stage: LeadStage,
    pub count: i64,
}

#[derive(Clone, Debug, Serialize)]
pub struct ManagerAnalyticsResponse {
    pub total_leads: i64,
    pub stage_counts: Vec<StageCount>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct CounsellorsQuery {
    pub team_id: Option<Uuid>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct LeadsQuery {
    pub limit: Option<u32>,
    pub offset: Option<u32>,
    pub stage: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct UpdateStageRequest {
    pub stage: LeadStage,
}

#[derive(Clone, Debug, Deserialize)]
pub struct AssignLeadRequest {
    pub owner_id: Uuid,
}
