use axum::{http::StatusCode, response::{IntoResponse, Response}, Json};
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("{0}")]
    BadRequest(String),
    #[error("Unauthorized access")]
    Unauthorized,
    #[error("Requested resource was not found")]
    NotFound,
    #[error("{0}")]
    Conflict(String),
    #[error("Database operation failed: {0}")]
    Database(#[from] sqlx::Error),
    #[error("Internal system failure: {0}")]
    Internal(String),
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
    status: u16,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, client_msg) = match &self {
            AppError::BadRequest(msg) => {
                tracing::warn!(error_type = "BadRequest", detail = %msg, "Invalid client input");
                (StatusCode::BAD_REQUEST, msg.clone())
            }
            AppError::Unauthorized => {
                tracing::warn!(error_type = "Unauthorized", "Rejected unauthenticated request");
                (StatusCode::UNAUTHORIZED, self.to_string())
            }
            AppError::NotFound => {
                tracing::warn!(error_type = "NotFound", "Requested entity missing");
                (StatusCode::NOT_FOUND, self.to_string())
            }
            AppError::Conflict(msg) => {
                tracing::warn!(error_type = "Conflict", detail = %msg, "Resource conflict");
                (StatusCode::CONFLICT, msg.clone())
            }
            AppError::Database(err) => {
                tracing::error!(cause = %err, "Database query failure");
                (StatusCode::INTERNAL_SERVER_ERROR, "Internal Server Error".into())
            }
            AppError::Internal(cause) => {
                tracing::error!(cause = %cause, "Internal system error");
                (StatusCode::INTERNAL_SERVER_ERROR, "Internal Server Error".into())
            }
        };
        let body = Json(ErrorBody { error: client_msg, status: status.as_u16() });
        (status, body).into_response()
    }
}
