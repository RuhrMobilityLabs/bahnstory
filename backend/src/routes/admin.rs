//! Moderation API (R6.7). Enabled only when `BAHNSTORY_ADMIN_TOKEN` is set; otherwise every
//! admin route answers 404. Usage: docs/operations.md.

use axum::{
    Json,
    extract::{FromRequestParts, Path, Query, State},
    http::{StatusCode, header, request::Parts},
};
use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;

use super::{
    rate_limit,
    stories::{adjust_places, delete_story},
};
use crate::{
    AppState,
    client_ip::ClientIp,
    error::{ApiError, ApiResult},
    model::{STORY_COLUMNS, Story, StoryRow},
    ratelimit::Action,
};

pub struct Admin;

impl FromRequestParts<AppState> for Admin {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let Some(expected) = state.config.admin_token.as_deref() else { return Err(ApiError::NotFound) };
        let Ok(ClientIp(ip)) = ClientIp::from_request_parts(parts, state).await;
        rate_limit(state, Action::Admin, ip)?;
        let given = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .unwrap_or_default();
        if bool::from(given.as_bytes().ct_eq(expected.as_bytes())) {
            Ok(Admin)
        } else {
            Err(ApiError::Unauthorized)
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    filter: Option<String>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct FlagEntry {
    reason: String,
    note: String,
    created_at: String,
}

#[derive(Debug, Serialize)]
pub struct ModerationItem {
    story: Story,
    hidden: bool,
    flag_count: i64,
    flags: Vec<FlagEntry>,
}

#[derive(sqlx::FromRow)]
struct ModerationRow {
    #[sqlx(flatten)]
    story: StoryRow,
    hidden: i64,
    flag_count: i64,
}

pub async fn list(_: Admin, State(state): State<AppState>, Query(query): Query<ListQuery>) -> ApiResult<Json<Vec<ModerationItem>>> {
    let condition = match query.filter.as_deref().unwrap_or("flagged") {
        "flagged" => "flag_count > 0",
        "hidden" => "hidden = 1",
        "all" => "1 = 1",
        _ => return Err(ApiError::BadRequest("invalid_request", "filter must be flagged, hidden or all")),
    };
    let sql = format!(
        "SELECT {STORY_COLUMNS}, hidden, flag_count FROM stories WHERE {condition}
         ORDER BY flag_count DESC, created_at DESC LIMIT 200"
    );
    let rows: Vec<ModerationRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql)).fetch_all(&state.pool).await?;
    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        let flags: Vec<FlagEntry> =
            sqlx::query_as("SELECT reason, note, created_at FROM flags WHERE story_id = ? ORDER BY created_at DESC")
                .bind(&row.story.id)
                .fetch_all(&state.pool)
                .await?;
        items.push(ModerationItem { story: row.story.into(), hidden: row.hidden != 0, flag_count: row.flag_count, flags });
    }
    Ok(Json(items))
}

pub async fn hide(_: Admin, State(state): State<AppState>, Path(id): Path<String>) -> ApiResult<StatusCode> {
    set_hidden(&state, &id, true).await
}

/// Unhiding clears the flags and marks the story as reviewed, so new flags no longer hide
/// it automatically (they are still listed for the operator).
pub async fn unhide(_: Admin, State(state): State<AppState>, Path(id): Path<String>) -> ApiResult<StatusCode> {
    sqlx::query("DELETE FROM flags WHERE story_id = ?").bind(&id).execute(&state.pool).await?;
    sqlx::query("UPDATE stories SET flag_count = 0, reviewed = 1 WHERE id = ?").bind(&id).execute(&state.pool).await?;
    set_hidden(&state, &id, false).await
}

pub async fn remove(_: Admin, State(state): State<AppState>, Path(id): Path<String>) -> ApiResult<StatusCode> {
    if delete_story(&state, &id).await? { Ok(StatusCode::NO_CONTENT) } else { Err(ApiError::NotFound) }
}

/// Change visibility; place suggestions only count visible stories.
async fn set_hidden(state: &AppState, id: &str, hidden: bool) -> ApiResult<StatusCode> {
    let mut tx = state.pool.begin().await?;
    let row: Option<(String, String, i64)> = sqlx::query_as("SELECT origin, destination, hidden FROM stories WHERE id = ?")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;
    let (origin, destination, was_hidden) = row.ok_or(ApiError::NotFound)?;
    if (was_hidden != 0) != hidden {
        sqlx::query("UPDATE stories SET hidden = ? WHERE id = ?").bind(i64::from(hidden)).bind(id).execute(&mut *tx).await?;
        adjust_places(&mut tx, &[&origin, &destination], if hidden { -1 } else { 1 }).await?;
    }
    tx.commit().await?;
    state.data_changed();
    Ok(StatusCode::NO_CONTENT)
}
