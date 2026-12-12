//! Place suggestions for the origin/destination fields (F4, V8).
//!
//! Sources: the built-in city list (`builtin = 1`), an imported GTFS stop list
//! (`builtin = 2`, see `stops.rs`) and places entered by users. User places are only
//! suggested once they were used in at least two visible stories, so a single typo or a
//! personal name does not end up in everyone's suggestions.
//!
//! Prefix matches come first (index range scan), then matches inside the name; cities
//! before stops, more used before less used.

use axum::{
    Json,
    extract::{Query, State},
};
use serde::Deserialize;

use super::rate_limit;
use crate::{AppState, client_ip::ClientIp, error::ApiResult, ratelimit::Action, text};

const MIN_USES: i64 = 2;
const MAX_RESULTS: i64 = 8;
/// Shared ORDER BY clause (a macro, so the SQL stays a string literal).
macro_rules! ranking {
    () => {
        " ORDER BY (builtin = 1) DESC, uses DESC, length(name) ASC, name ASC"
    };
}

#[derive(Debug, Deserialize)]
pub struct SuggestQuery {
    q: Option<String>,
}

pub async fn suggest(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    Query(query): Query<SuggestQuery>,
) -> ApiResult<Json<Vec<String>>> {
    let q = text::fold(&text::clean(query.q.as_deref().unwrap_or_default(), false));
    if q.is_empty() || q.chars().count() > 80 {
        return Ok(Json(Vec::new()));
    }
    rate_limit(&state, Action::Search, ip)?;
    // Upper bound of the prefix range: every string starting with `q` sorts below it.
    let upper = format!("{q}\u{10FFFF}");
    let mut names: Vec<String> = sqlx::query_scalar(concat!(
        "SELECT name FROM places WHERE folded >= ?1 AND folded < ?2 AND (builtin > 0 OR uses >= ?3)",
        ranking!(),
        " LIMIT ?4"
    ))
    .bind(&q)
    .bind(&upper)
    .bind(MIN_USES)
    .bind(MAX_RESULTS)
    .fetch_all(&state.pool)
    .await?;
    let remaining = MAX_RESULTS - names.len() as i64;
    if remaining > 0 && q.chars().count() >= 2 {
        let inside: Vec<String> = sqlx::query_scalar(concat!(
            "SELECT name FROM places WHERE folded LIKE ?1 ESCAPE '\\'",
            " AND NOT (folded >= ?2 AND folded < ?3) AND (builtin > 0 OR uses >= ?4)",
            ranking!(),
            " LIMIT ?5"
        ))
        .bind(format!("%{}%", text::escape_like(&q)))
        .bind(&q)
        .bind(&upper)
        .bind(MIN_USES)
        .bind(remaining)
        .fetch_all(&state.pool)
        .await?;
        names.extend(inside);
    }
    Ok(Json(names))
}
