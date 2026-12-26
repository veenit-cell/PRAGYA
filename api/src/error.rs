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
