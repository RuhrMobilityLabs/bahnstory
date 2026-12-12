//! Delivery of the React build (ADR-005): precompressed files, long-lived caching for
//! hashed assets, `no-cache` for everything else, SPA fallback to `index.html` for
//! page routes (paths without a file extension). Missing files are a plain 404.

use std::path::Path;

use axum::{
    Router,
    extract::Request,
    handler::HandlerWithoutStateExt,
    http::{HeaderValue, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
};
use tower::ServiceExt;
use tower_http::services::{ServeDir, ServeFile};

pub fn router<S: Clone + Send + Sync + 'static>(dir: &Path) -> Router<S> {
    let index = ServeFile::new(dir.join("index.html")).precompressed_br().precompressed_gzip();
    let spa_fallback = move |request: Request| {
        let index = index.clone();
        async move {
            let path = request.uri().path();
            let last_segment = path.rsplit('/').next().unwrap_or_default();
            if last_segment.contains('.') || path.starts_with("/assets/") {
                return StatusCode::NOT_FOUND.into_response();
            }
            match index.oneshot(request).await {
                Ok(response) => response.into_response(),
                Err(err) => match err {},
            }
        }
    };
    let files = ServeDir::new(dir)
        .precompressed_br()
        .precompressed_gzip()
        .append_index_html_on_directories(false)
        .fallback(spa_fallback.into_service());
    Router::new().fallback_service(files).layer(middleware::from_fn(cache_headers))
}

async fn cache_headers(request: Request, next: Next) -> Response {
    let immutable = request.uri().path().starts_with("/assets/");
    let mut response = next.run(request).await;
    let value = if immutable && response.status().is_success() {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    response.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static(value));
    response
}
