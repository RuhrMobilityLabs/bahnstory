//! Statistics (`/api/stats`) and the PDF report (`/api/report.pdf`).
//! Only visible stories are counted. See docs/plan/10-v2-features.md (V3–V5).

use std::{sync::Arc, time::Duration};

use axum::{
    Json,
    extract::{Query, State},
    http::{HeaderValue, header},
    response::{IntoResponse, Response},
};

use super::rate_limit;
use crate::{
    AppState,
    client_ip::ClientIp,
    error::{ApiError, ApiResult},
    filter::{Filter, FilterQuery},
    ratelimit::Action,
    report::{self, Aggregate},
};

/// Statistics for the filter; cached per filter and data version.
pub async fn stats(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    Query(query): Query<FilterQuery>,
) -> ApiResult<Json<Arc<Aggregate>>> {
    let filter = Filter::parse(&query)?;
    let version = state.version();
    let key = filter.cache_key();
    if let Some(cached) = state.stats_cache.get(&key, version) {
        return Ok(Json(cached));
    }
    if !filter.is_empty() {
        rate_limit(&state, Action::Search, ip)?;
    }
    let aggregate = Arc::new(report::compute(&state.pool, &filter).await?);
    state.stats_cache.put(key, version, aggregate.clone());
    Ok(Json(aggregate))
}

/// The PDF report for the filter (download).
pub async fn report(State(state): State<AppState>, ClientIp(ip): ClientIp, Query(query): Query<FilterQuery>) -> ApiResult<Response> {
    let filter = Filter::parse(&query)?;
    let version = state.version();
    let key = filter.cache_key();
    let today = time::OffsetDateTime::now_utc().date();
    let generated = format!("{:04}-{:02}-{:02}", today.year(), u8::from(today.month()), today.day());
    let pdf = match state.report_cache.get(&format!("{generated}|{key}"), version) {
        Some(pdf) => pdf,
        None => {
            rate_limit(&state, Action::Report, ip)?;
            // At most two renders at a time; others wait briefly or are asked to retry.
            let _slot = tokio::time::timeout(Duration::from_secs(8), state.report_slots.clone().acquire_owned())
                .await
                .map_err(|_| ApiError::RateLimited { retry_after_secs: 10 })?
                .map_err(|e| ApiError::Internal(e.into()))?;
            let aggregate = report::compute(&state.pool, &filter).await?;
            let input = report::load_input(&state.pool, &filter, aggregate, generated.clone()).await?;
            let bytes = tokio::task::spawn_blocking(move || report::render(&input))
                .await
                .map_err(|e| ApiError::Internal(e.into()))?
                .map_err(ApiError::Internal)?;
            let pdf = Arc::new(bytes);
            state.report_cache.put(format!("{generated}|{key}"), version, pdf.clone());
            pdf
        }
    };
    let filename = format!("attachment; filename=\"bahnstory-bericht-{generated}.pdf\"");
    let mut response = pdf.as_ref().clone().into_response();
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static("application/pdf"));
    headers.insert(header::CONTENT_DISPOSITION, HeaderValue::from_str(&filename).expect("ascii header"));
    Ok(response)
}
