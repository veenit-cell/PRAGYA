use crate::{
    crm::models::LeadStage,
    error::ApiError,
    policy::Role,
};

/// Validates stage transitions in the admissions counselling pipeline.
pub fn validate_stage_transition(
    from: LeadStage,
    to: LeadStage,
    actor_role: Role,
) -> Result<(), ApiError> {
    if from == to {
        return Ok(());
    }

    let allowed = match from {
        LeadStage::New => matches!(
            to,
            LeadStage::Contacted | LeadStage::Qualified | LeadStage::ClosedLost
        ),
        LeadStage::Contacted => matches!(
            to,
            LeadStage::Qualified | LeadStage::CounsellingScheduled | LeadStage::ClosedLost
        ),
        LeadStage::Qualified => matches!(
            to,
            LeadStage::CounsellingScheduled | LeadStage::ApplicationStarted | LeadStage::ClosedLost
        ),
        LeadStage::CounsellingScheduled => matches!(
            to,
            LeadStage::ApplicationStarted | LeadStage::Enrolled | LeadStage::ClosedLost
        ),
        LeadStage::ApplicationStarted => {
            matches!(to, LeadStage::Enrolled | LeadStage::ClosedLost)
        }
        LeadStage::Enrolled => false,
        LeadStage::ClosedLost => {
            matches!(to, LeadStage::Contacted)
                && matches!(actor_role, Role::TeamLead | Role::Manager)
        }
    };

    if allowed {
        Ok(())
    } else {
        Err(ApiError::InvalidTransition(format!(
            "cannot transition lead from '{}' to '{}' as '{}'",
            from.as_str(),
            to.as_str(),
            actor_role.as_str()
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_forward_transitions_succeed() {
        assert!(validate_stage_transition(
            LeadStage::New,
            LeadStage::Contacted,
            Role::Counsellor
        )
        .is_ok());
        assert!(validate_stage_transition(
            LeadStage::CounsellingScheduled,
            LeadStage::Enrolled,
            Role::Counsellor
        )
        .is_ok());
    }

    #[test]
    fn invalid_skip_or_reopen_by_counsellor_is_rejected() {
        assert!(validate_stage_transition(
            LeadStage::New,
            LeadStage::Enrolled,
            Role::Manager
        )
        .is_err());
        assert!(validate_stage_transition(
            LeadStage::ClosedLost,
            LeadStage::Contacted,
            Role::Counsellor
        )
        .is_err());
        assert!(validate_stage_transition(
            LeadStage::ClosedLost,
            LeadStage::Contacted,
            Role::TeamLead
        )
        .is_ok());
    }
}
