use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Bad request: {0}")]
    BadRequest(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Conflict: {message}")]
    Conflict {
        message: String,
        similar_thought_id: String,
        similarity_score: f64,
        similar_summary: String,
    },

    #[error("Rate limited")]
    RateLimited { retry_after: u64 },

    #[error("Internal error: {0}")]
    Internal(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, body) = match self {
            AppError::BadRequest(msg) => (
                StatusCode::BAD_REQUEST,
                json!({
                    "error": "bad_request",
                    "message": msg
                }),
            ),
            AppError::NotFound(msg) => (
                StatusCode::NOT_FOUND,
                json!({
                    "error": "not_found",
                    "message": msg
                }),
            ),
            AppError::Conflict {
                message,
                similar_thought_id,
                similarity_score,
                similar_summary,
            } => (
                StatusCode::CONFLICT,
                json!({
                    "error": "conflict",
                    "message": message,
                    "similar_thought_id": similar_thought_id,
                    "similarity_score": similarity_score,
                    "similar_summary": similar_summary
                }),
            ),
            AppError::RateLimited { retry_after } => {
                return (
                    StatusCode::TOO_MANY_REQUESTS,
                    [("Retry-After", retry_after.to_string())],
                    Json(json!({
                        "error": "rate_limited",
                        "message": format!("Rate limit exceeded. Retry after {} seconds", retry_after)
                    })),
                )
                    .into_response();
            }
            AppError::Internal(msg) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                json!({
                    "error": "internal_error",
                    "message": msg
                }),
            ),
        };

        (status, Json(body)).into_response()
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(err: rusqlite::Error) -> Self {
        AppError::Internal(format!("Database error: {}", err))
    }
}
