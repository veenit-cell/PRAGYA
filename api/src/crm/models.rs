use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::ApiError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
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
            if !(7..=15).contains(&digits) {
                return Err(ApiError::Validation(
                    "phone must contain between 7 and 15 digits".to_string(),
                ));
            }
        }

        if let Some(email) = self.email.as_deref().filter(|e| !e.trim().is_empty()) {
            let trimmed = email.trim();
            let valid = trimmed.len() <= 254
                && trimmed
                    .split_once('@')
                    .is_some_and(|(l, d)| !l.is_empty() && d.contains('.'));
            if !valid {
                return Err(ApiError::Validation(
                    "email must be a valid email address".to_string(),
                ));
            }
        }

        Ok(())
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
            return Err(ApiError::Validation("task title must be 1..=120 characters".to_string()));
        }
        if self.due_at <= Utc::now() {
            return Err(ApiError::Validation("task due_at must be in the future".to_string()));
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
