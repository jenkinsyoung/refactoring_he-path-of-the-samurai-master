use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Serialize)]
pub struct ErrorDetails {
    pub code: String,
    pub message: String,
    pub trace_id: String,
}

#[derive(Debug, Serialize)]
pub struct ErrorBody {
    pub ok: bool,
    pub error: ErrorDetails,
}

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("Upstream timeout")]
    UpstreamTimeout,
    #[error("Upstream 403")]
    UpstreamForbidden,
    #[error("Database error")]
    DbError,
    #[error("Not found")]
    NotFound,
    #[error("Bad request: {0}")]
    BadRequest(String),
    #[error("Unknown error")]
    Unknown,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let trace_id = Uuid::new_v4().to_string();
        let (code, message) = match &self {
            ApiError::UpstreamTimeout => ("UPSTREAM_TIMEOUT", "External service timeout"),
            ApiError::UpstreamForbidden => ("UPSTREAM_403", "Upstream forbidden"),
            ApiError::DbError => ("DB_ERROR", "Database error"),
            ApiError::NotFound => ("NOT_FOUND", "Not found"),
            ApiError::BadRequest(msg) => ("BAD_REQUEST", msg.as_str()),
            ApiError::Unknown => ("UNKNOWN", "Unknown error"),
        };

        let body = ErrorBody {
            ok: false,
            error: ErrorDetails {
                code: code.to_string(),
                message: message.to_string(),
                trace_id,
            },
        };

        (StatusCode::OK, Json(body)).into_response()
    }
}

pub type ApiResult<T> = Result<T, ApiError>;

impl From<sqlx::Error> for ApiError {
    fn from(_: sqlx::Error) -> Self {
        ApiError::DbError
    }
}

impl From<reqwest::Error> for ApiError {
    fn from(err: reqwest::Error) -> Self {
        if err.is_timeout() {
            ApiError::UpstreamTimeout
        } else {
            ApiError::Unknown
        }
    }
}
