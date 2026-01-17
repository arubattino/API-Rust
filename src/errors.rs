use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;
use thiserror::Error;
use validator::ValidationErrors;

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("Invalid UUID")]
    InvalidUuid,

    #[error("User not found")]
    NotFound,

    #[error("Validation error: {0}")]
    ValidationError(String),

    #[error(transparent)]
    Validation(#[from] ValidationErrors),

    #[error(transparent)]
    Anyhow(#[from] anyhow::Error),
}

// To map ApiError -> HTTP Response
impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, error_message) = match &self {
            ApiError::InvalidUuid => (StatusCode::BAD_REQUEST, self.to_string()),
            ApiError::NotFound => (StatusCode::NOT_FOUND, self.to_string()),
            ApiError::ValidationError(msg) => (StatusCode::BAD_REQUEST, msg.clone()),
            ApiError::Validation(validation_errors) => {
                (StatusCode::BAD_REQUEST, validation_errors.to_string())
            }
            ApiError::Anyhow(_) => {
                (StatusCode::INTERNAL_SERVER_ERROR, "An unexpected error occurred".into())
            }
        };

        let body = axum::Json(json!({ "error": error_message }));
        (status, body).into_response()
    }
}
