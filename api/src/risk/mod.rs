//! Tenant-bound advisory risk inference components.

mod inference;

pub use inference::{
    event_key, score_window, AdvisoryRisk, InferenceError, RiskFeatures, SessionWindow,
    MODEL_VERSION,
};
