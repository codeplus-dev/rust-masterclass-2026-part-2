//! Centralized Production Error Handling with IntoResponse

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;
use thiserror::Error;

#[allow(dead_code)]
#[derive(Debug, Error)]
pub enum AppError {
    #[error("Requested resource was not found")]
    NotFound,

    #[error("Validation failed: {0}")]
    ValidationFailed(String),

    #[error("Unauthorized access")]
    Unauthorized,

    #[error("Internal system failure: {0}")]
    InternalError(String),
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
    status: u16,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, client_msg) = match &self {
            AppError::NotFound => {
                tracing::warn!(error_type = "NotFound", "Client requested missing entity");
                (StatusCode::NOT_FOUND, self.to_string())
            }
            AppError::ValidationFailed(msg) => {
                tracing::warn!(error_type = "Validation", detail = %msg, "Invalid input");
                (StatusCode::BAD_REQUEST, self.to_string())
            }
            AppError::Unauthorized => {
                tracing::warn!(error_type = "Unauthorized", "Rejected unauthenticated request");
                (StatusCode::UNAUTHORIZED, self.to_string())
            }
            AppError::InternalError(root_cause) => {
                tracing::error!(cause = %root_cause, "Internal server failure");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Internal Server Error".to_string(),
                )
            }
        };

        let body = Json(ErrorBody {
            error: client_msg,
            status: status.as_u16(),
        });
        (status, body).into_response()
    }
}
