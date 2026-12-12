//! bahnstory backend: REST API + static frontend delivery.
//! Architecture: docs/plan/05-architecture.md, API reference: docs/api.md.

pub mod cache;
pub mod calc;
pub mod captcha;
pub mod client_ip;
pub mod config;
pub mod db;
pub mod error;
pub mod filter;
pub mod model;
mod places_data;
pub mod ratelimit;
pub mod report;
pub mod routes;
pub mod security;
pub mod static_files;
pub mod stops;
pub mod text;
pub mod validate;

use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};

use axum::{
    Router,
    extract::{DefaultBodyLimit, Request},
    http::{HeaderValue, header},
    middleware::{self, Next},
    response::Response,
};
use sqlx::SqlitePool;
use time::OffsetDateTime;
use tower_http::{compression::CompressionLayer, timeout::TimeoutLayer};

use crate::{config::Config, ratelimit::RateLimiter};

/// Shared application state.
#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub config: Arc<Config>,
    pub keys: Arc<Keys>,
    pub limiter: Arc<RateLimiter>,
    /// Increased on every change of the stories; cached stats and reports carry the
    /// version they were computed for.
    pub data_version: Arc<AtomicU64>,
    /// Statistics per filter (`/api/stats`).
    pub stats_cache: Arc<cache::TtlCache<Arc<report::Aggregate>>>,
    /// Rendered PDF reports per filter.
    pub report_cache: Arc<cache::TtlCache<Arc<Vec<u8>>>>,
    /// Limits concurrent PDF renders (CPU-bound).
    pub report_slots: Arc<tokio::sync::Semaphore>,
}

/// Keys derived from the master secret (see `captcha::derive_key`).
pub struct Keys {
    /// Signs proof-of-work challenges.
    pub captcha: Vec<u8>,
    /// Pseudonymises client IPs for flag deduplication.
    pub pseudonym: Vec<u8>,
}

impl AppState {
    pub async fn new(config: Config, pool: SqlitePool) -> anyhow::Result<Self> {
        let master = match &config.secret {
            Some(secret) => secret.as_bytes().to_vec(),
            None => db::server_secret(&pool).await?,
        };
        let keys = Keys { captcha: captcha::derive_key(&master, "captcha"), pseudonym: captcha::derive_key(&master, "pseudonym") };
        let limiter = RateLimiter::new(config.rate_limits.clone());
        Ok(AppState {
            pool,
            config: Arc::new(config),
            keys: Arc::new(keys),
            limiter: Arc::new(limiter),
            data_version: Arc::new(AtomicU64::new(1)),
            stats_cache: Arc::new(cache::TtlCache::new(Duration::from_secs(60), 64)),
            report_cache: Arc::new(cache::TtlCache::new(Duration::from_secs(600), 16)),
            report_slots: Arc::new(tokio::sync::Semaphore::new(2)),
        })
    }

    /// Call after every write to the stories: invalidates cached stats and reports.
    pub fn data_changed(&self) {
        self.data_version.fetch_add(1, Ordering::Relaxed);
    }

    pub fn version(&self) -> u64 {
        self.data_version.load(Ordering::Relaxed)
    }
}

/// Maximum accepted request body (JSON stories are < 4 KiB).
pub const BODY_LIMIT: usize = 32 * 1024;

pub fn app(state: AppState) -> Router {
    let api = routes::api()
        .layer(DefaultBodyLimit::max(BODY_LIMIT))
        .layer(middleware::from_fn(no_store));
    let router = Router::new()
        .nest("/api", api)
        .merge(static_files::router(&state.config.static_dir))
        .with_state(state);
    security::apply(router)
        .layer(CompressionLayer::new())
        .layer(TimeoutLayer::with_status_code(axum::http::StatusCode::REQUEST_TIMEOUT, Duration::from_secs(15)))
        .layer(middleware::from_fn(log_requests))
}

async fn no_store(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    response.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

/// Request log without client IPs, query strings or bodies (privacy, R7.4).
async fn log_requests(request: Request, next: Next) -> Response {
    let method = request.method().clone();
    let path = request.uri().path().to_owned();
    let started = std::time::Instant::now();
    let response = next.run(request).await;
    if path.starts_with("/api/") {
        tracing::info!(
            %method,
            path = %redact_ids(&path),
            status = response.status().as_u16(),
            ms = started.elapsed().as_millis() as u64,
            "request"
        );
    }
    response
}

/// Story IDs in paths are replaced so logs cannot be correlated with content.
fn redact_ids(path: &str) -> String {
    let mut parts: Vec<&str> = path.split('/').collect();
    for i in 1..parts.len() {
        if parts[i - 1] == "stories" && !parts[i].is_empty() {
            parts[i] = ":id";
        }
    }
    parts.join("/")
}

pub fn now_unix() -> i64 {
    OffsetDateTime::now_utc().unix_timestamp()
}

/// Timestamp with fixed precision, so that string order equals time order.
pub fn now_rfc3339() -> String {
    let format = time::macros::format_description!("[year]-[month]-[day]T[hour]:[minute]:[second].[subsecond digits:3]Z");
    OffsetDateTime::now_utc().format(&format).expect("formattable timestamp")
}

fn days_ago_rfc3339(days: i64) -> String {
    let format = time::macros::format_description!("[year]-[month]-[day]T[hour]:[minute]:[second].[subsecond digits:3]Z");
    (OffsetDateTime::now_utc() - time::Duration::days(days)).format(&format).expect("formattable timestamp")
}

/// Periodic housekeeping: prune rate-limit buckets and expired challenges.
pub fn spawn_housekeeping(state: AppState) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(60));
        loop {
            interval.tick().await;
            state.limiter.prune();
            if let Err(err) = db::cleanup(&state.pool, now_unix(), &days_ago_rfc3339(db::FLAG_PSEUDONYM_DAYS)).await {
                tracing::warn!(error = ?err, "cleanup failed");
            }
        }
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn redacts_story_ids() {
        assert_eq!(super::redact_ids("/api/stories/abc123/flag"), "/api/stories/:id/flag");
        assert_eq!(super::redact_ids("/api/admin/stories/abc/hide"), "/api/admin/stories/:id/hide");
        assert_eq!(super::redact_ids("/api/stories"), "/api/stories");
    }
}
