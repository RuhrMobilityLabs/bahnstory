//! API error type. Every error is returned as JSON:
//! `{ "error": "<code>", "message": "<German text>", "field": "<name>"? }`.

use axum::{
    Json,
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Serialize;

#[derive(Debug)]
pub enum ApiError {
    /// Input failed validation; `field` names the offending input.
    Validation { field: &'static str, message: String },
    BadRequest(&'static str, &'static str),
    CaptchaInvalid,
    Forbidden,
    Unauthorized,
    NotFound,
    RateLimited { retry_after_secs: u64 },
    Internal(anyhow::Error),
}

pub type ApiResult<T> = Result<T, ApiError>;

#[derive(Serialize)]
struct Body<'a> {
    error: &'a str,
    message: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    field: Option<&'a str>,
}

impl ApiError {
    pub fn validation(field: &'static str, message: impl Into<String>) -> Self {
        ApiError::Validation { field, message: message.into() }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code, message, field): (StatusCode, &str, String, Option<&str>) = match &self {
            ApiError::Validation { field, message } => {
                (StatusCode::UNPROCESSABLE_ENTITY, "validation", message.clone(), Some(field))
            }
            ApiError::BadRequest(code, message) => (StatusCode::BAD_REQUEST, code, (*message).into(), None),
            ApiError::CaptchaInvalid => (
                StatusCode::BAD_REQUEST,
                "captcha_invalid",
                "Der Spam-Schutz ist abgelaufen oder ungültig. Bitte versuch es noch einmal.".into(),
                None,
            ),
            ApiError::Forbidden => (
                StatusCode::FORBIDDEN,
                "forbidden",
                "Du darfst diesen Eintrag nicht ändern.".into(),
                None,
            ),
            ApiError::Unauthorized => (StatusCode::UNAUTHORIZED, "unauthorized", "Nicht angemeldet.".into(), None),
            ApiError::NotFound => (
                StatusCode::NOT_FOUND,
                "not_found",
                "Nicht gefunden.".into(),
                None,
            ),
            ApiError::RateLimited { .. } => (
                StatusCode::TOO_MANY_REQUESTS,
                "rate_limited",
                "Zu viele Anfragen. Bitte warte kurz und versuch es dann noch einmal.".into(),
                None,
            ),
            ApiError::Internal(err) => {
                tracing::error!(error = ?err, "internal error");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal",
                    "Da ist etwas schiefgelaufen. Bitte versuch es später noch einmal.".into(),
                    None,
                )
            }
        };
        let mut response = (status, Json(Body { error: code, message: &message, field })).into_response();
        if let ApiError::RateLimited { retry_after_secs } = self
            && let Ok(value) = HeaderValue::from_str(&retry_after_secs.to_string())
        {
            response.headers_mut().insert(header::RETRY_AFTER, value);
        }
        response
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(err: sqlx::Error) -> Self {
        ApiError::Internal(err.into())
    }
}

impl From<anyhow::Error> for ApiError {
    fn from(err: anyhow::Error) -> Self {
        ApiError::Internal(err)
    }
}
