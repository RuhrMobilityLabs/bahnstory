//! API routes, mounted under `/api`. Reference: docs/api.md.

mod admin;
mod export;
mod meta;
mod places;
mod stats;
mod stories;

use axum::{
    Router,
    extract::{FromRequest, Request, rejection::JsonRejection},
    routing::{delete, get, patch, post},
};
use serde::de::DeserializeOwned;

use crate::{AppState, error::ApiError, ratelimit::Action};

pub fn api() -> Router<AppState> {
    Router::new()
        .route("/health", get(meta::health))
        .route("/config", get(meta::config))
        .route("/challenge", get(meta::challenge))
        .route("/stories", get(stories::list).post(stories::create))
        .route("/stories/{id}", get(stories::get).put(stories::update).delete(stories::remove))
        .route("/stories/{id}/flag", post(stories::flag))
        .route("/stories/{id}/refund", patch(stories::set_refund))
        .route("/stories/{id}/token-check", post(stories::check_token))
        .route("/report.pdf", get(stats::report))
        .route("/export.json", get(export::json))
        .route("/export.csv", get(export::csv))
        .route("/stats", get(stats::stats))
        .route("/places", get(places::suggest))
        .route("/admin/stories", get(admin::list))
        .route("/admin/stories/{id}/hide", post(admin::hide))
        .route("/admin/stories/{id}/unhide", post(admin::unhide))
        .route("/admin/stories/{id}", delete(admin::remove))
        .fallback(|| async { ApiError::NotFound })
}

/// JSON body extractor that reports malformed input as our JSON error.
pub struct JsonBody<T>(pub T);

impl<T: DeserializeOwned, S: Send + Sync> FromRequest<S> for JsonBody<T> {
    type Rejection = ApiError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        match axum::Json::<T>::from_request(req, state).await {
            Ok(axum::Json(value)) => Ok(JsonBody(value)),
            Err(JsonRejection::MissingJsonContentType(_)) => {
                Err(ApiError::BadRequest("invalid_request", "Bitte JSON senden (Content-Type: application/json)."))
            }
            Err(_) => Err(ApiError::BadRequest("invalid_request", "Ungültige Anfrage.")),
        }
    }
}

fn rate_limit(state: &AppState, action: Action, ip: std::net::IpAddr) -> Result<(), ApiError> {
    state.limiter.check(action, ip).map_err(|retry_after_secs| ApiError::RateLimited { retry_after_secs })
}
