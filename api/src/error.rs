use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;
use thiserror::Error;

/// Structured API error that never exposes internal secrets or raw PII.
#[derive(Debug, Error)]
pub enum ApiError {
    #[error("configuration error")]
    Config,
    #[error("database unavailable")]
    DatabaseUnavailable,
    #[error("unauthorized")]
    Unauthorized,
    #[error("forbidden: {0}")]
    Forbidden(&'static str),
    #[error("not found")]
    NotFound,
    #[error("conflict")]
    Conflict,
    #[error("too many requests")]
    TooManyRequests,
    #[error("session read budget exceeded")]
    ReadBudgetExceeded,
    #[error("validation error: {0}")]
    Validation(String),
    #[error("invalid state transition: {0}")]
    InvalidTransition(String),
    #[error("not implemented in current phase")]
    NotImplemented,
}

#[derive(Serialize)]
struct ErrorBody {
    error: &'static str,
    message: String,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, error, message) = match self {
            ApiError::Config => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "configuration_error",
                "Server configuration error".to_string(),
            ),
            ApiError::DatabaseUnavailable => (
                StatusCode::SERVICE_UNAVAILABLE,
                "database_unavailable",
                "Database connectivity check failed".to_string(),
            ),
            ApiError::Unauthorized => (
                StatusCode::UNAUTHORIZED,
                "unauthorized",
                "Authentication and device context required".to_string(),
            ),
            ApiError::Forbidden(reason) => {
                (StatusCode::FORBIDDEN, "forbidden", reason.to_string())
            }
            ApiError::NotFound => (
                StatusCode::NOT_FOUND,
                "not_found",
                "Requested resource was not found".to_string(),
            ),
            ApiError::Conflict => (
                StatusCode::CONFLICT,
                "conflict",
                "The record changed before this request could be applied".to_string(),
            ),
            ApiError::TooManyRequests => (
                StatusCode::TOO_MANY_REQUESTS,
                "rate_limited",
                "Too many sign-in attempts. Try again later.".to_string(),
            ),
            ApiError::ReadBudgetExceeded => (
                StatusCode::TOO_MANY_REQUESTS,
                "read_budget_exceeded",
                "Session record-view budget exceeded. Try again later.".to_string(),
            ),
            ApiError::Validation(msg) => (StatusCode::BAD_REQUEST, "validation_error", msg),
            ApiError::InvalidTransition(msg) => {
                (StatusCode::UNPROCESSABLE_ENTITY, "invalid_transition", msg)
            }
            ApiError::NotImplemented => (
                StatusCode::NOT_IMPLEMENTED,
                "not_implemented",
                "Endpoint scheduled for a later implementation phase".to_string(),
            ),
        };

        (status, Json(ErrorBody { error, message })).into_response()
    }
}
