//! Story CRUD, list/search and flagging (R1–R3, R5, R6).

use axum::{
    Json,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use rand::{Rng, RngExt};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use sqlx::{QueryBuilder, Sqlite, SqliteConnection};
use subtle::ConstantTimeEq;
use time::OffsetDateTime;

use super::{JsonBody, rate_limit};
use crate::{
    AppState, captcha,
    client_ip::ClientIp,
    error::{ApiError, ApiResult},
    filter::{Filter, FilterQuery},
    model::{
        CreateRequest, FlagReason, LegMode, NewStory, RefundRequest, STORY_COLUMNS, Story, StoryRow, UpdateRequest,
        enum_list_json,
    },
    now_rfc3339, now_unix,
    ratelimit::{Action, IpKey},
    text, validate,
};

pub const PAGE_SIZE: u32 = 20;
const MAX_PAGE_SIZE: u32 = 50;
const MAX_QUERY: usize = 100;

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    kind: Option<String>,
    q: Option<String>,
    cursor: Option<String>,
    limit: Option<String>,
    #[serde(flatten)]
    filter: FilterQuery,
}

#[derive(Debug, Serialize)]
pub struct Page {
    items: Vec<Story>,
    next_cursor: Option<String>,
    /// Number of matching stories; only on the first page.
    #[serde(skip_serializing_if = "Option::is_none")]
    total: Option<i64>,
}

/// Validated list/search conditions.
struct Conditions {
    kind: Option<&'static str>,
    words: Vec<String>,
    filter: Filter,
}

impl Conditions {
    fn parse(query: &ListQuery) -> ApiResult<Self> {
        let kind = match query.kind.as_deref().filter(|k| !k.is_empty()) {
            None => None,
            Some("problem") => Some("problem"),
            Some("positive") => Some("positive"),
            Some(_) => return Err(ApiError::BadRequest("invalid_request", "Unbekannter Filter.")),
        };
        let mut words = Vec::new();
        if let Some(q) = query.q.as_deref() {
            let q = text::clean(q, false);
            if q.chars().count() > MAX_QUERY {
                return Err(ApiError::validation("q", "Der Suchbegriff ist zu lang."));
            }
            words = text::fold(&q).split(' ').filter(|w| !w.is_empty()).take(5).map(str::to_owned).collect();
        }
        Ok(Conditions { kind, words, filter: Filter::parse(&query.filter)? })
    }

    /// Append `AND …` conditions. Words of 3+ characters use the trigram FTS5 index;
    /// shorter words fall back to `LIKE`.
    fn push_sql(&self, sql: &mut QueryBuilder<Sqlite>) {
        if let Some(kind) = self.kind {
            sql.push(" AND kind = ").push_bind(kind);
        }
        let (long, short): (Vec<&String>, Vec<&String>) = self.words.iter().partition(|w| w.chars().count() >= 3);
        if !long.is_empty() {
            let expr = long.iter().map(|w| format!("\"{}\"", w.replace('"', "\"\""))).collect::<Vec<_>>().join(" AND ");
            sql.push(" AND id IN (SELECT story_id FROM stories_fts WHERE stories_fts MATCH ").push_bind(expr).push(")");
        }
        for word in short {
            sql.push(" AND search_text LIKE ").push_bind(format!("%{}%", text::escape_like(word))).push(" ESCAPE '\\'");
        }
        self.filter.push_sql(sql);
    }
}

pub async fn list(State(state): State<AppState>, ClientIp(ip): ClientIp, Query(query): Query<ListQuery>) -> ApiResult<Json<Page>> {
    let conditions = Conditions::parse(&query)?;
    if !conditions.words.is_empty() || !conditions.filter.is_empty() {
        rate_limit(&state, Action::Search, ip)?;
    }
    let limit = query.limit.as_deref().and_then(|l| l.parse::<u32>().ok()).unwrap_or(PAGE_SIZE).clamp(1, MAX_PAGE_SIZE);
    let mut sql = QueryBuilder::<Sqlite>::new(format!("SELECT {STORY_COLUMNS} FROM stories WHERE hidden = 0"));
    conditions.push_sql(&mut sql);

    let first_page = query.cursor.as_deref().is_none_or(str::is_empty);
    if let Some(cursor) = query.cursor.as_deref().filter(|c| !c.is_empty()) {
        let (created_at, id) = decode_cursor(cursor)
            .ok_or(ApiError::BadRequest("invalid_request", "Ungültige Seitenangabe."))?;
        sql.push(" AND (created_at < ")
            .push_bind(created_at.clone())
            .push(" OR (created_at = ")
            .push_bind(created_at)
            .push(" AND id < ")
            .push_bind(id)
            .push("))");
    }

    sql.push(" ORDER BY created_at DESC, id DESC LIMIT ").push_bind(i64::from(limit) + 1);
    let mut rows: Vec<StoryRow> = sql.build_query_as().fetch_all(&state.pool).await?;

    let next_cursor = if rows.len() > limit as usize {
        rows.truncate(limit as usize);
        rows.last().map(|last| encode_cursor(&last.created_at, &last.id))
    } else {
        None
    };
    let total = if first_page && next_cursor.is_none() {
        Some(rows.len() as i64)
    } else if first_page {
        let mut count = QueryBuilder::<Sqlite>::new("SELECT COUNT(*) FROM stories WHERE hidden = 0");
        conditions.push_sql(&mut count);
        Some(count.build_query_scalar().fetch_one(&state.pool).await?)
    } else {
        None
    };
    Ok(Json(Page { items: rows.into_iter().map(Story::from).collect(), next_cursor, total }))
}

pub async fn get(State(state): State<AppState>, Path(id): Path<String>) -> ApiResult<Json<Story>> {
    let row = fetch_visible(&state, &id).await?.ok_or(ApiError::NotFound)?;
    Ok(Json(row.into()))
}

#[derive(Serialize)]
pub struct Created {
    story: Story,
    edit_token: String,
}

pub async fn create(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    JsonBody(request): JsonBody<CreateRequest>,
) -> ApiResult<impl IntoResponse> {
    if !request.website.is_empty() {
        return Err(ApiError::BadRequest("invalid_request", "Ungültige Anfrage."));
    }
    let story = validate::story(&request.story, today())?;

    // Proof of work first: requests without valid work never touch the rate limiter state
    // of honest clients sharing an IP, and never reach the database.
    let (signature, expires) = verify_captcha(&state, request.captcha.as_ref())?;
    rate_limit(&state, Action::Create, ip)?;

    let id = new_id();
    let (token, token_hash) = new_edit_token();
    let now = now_rfc3339();

    let mut tx = state.pool.begin().await?;
    consume_captcha(&mut tx, &signature, expires).await?;
    sqlx::query(
        "INSERT INTO stories (id, kind, created_at, edit_token_hash, travel_date, origin, destination, mode, line,
            planned_departure, planned_arrival, actual_arrival, planned_minutes, actual_minutes, delay_minutes,
            reasons, alternatives, cost_effect, cost_amount_cents, tags, comment, search_text,
            details, door_planned_minutes, door_actual_minutes, ride_planned_minutes, ride_actual_minutes,
            wait_planned_minutes, wait_actual_minutes, refund, origin_key, destination_key, line_keys)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(story.kind.as_str())
    .bind(&now)
    .bind(&token_hash)
    .bind(&story.date)
    .bind(&story.origin)
    .bind(&story.destination)
    .bind(story.mode.as_str())
    .bind(&story.line)
    .bind(&story.planned_departure)
    .bind(&story.planned_arrival)
    .bind(&story.actual_arrival)
    .bind(story.planned_minutes)
    .bind(story.actual_minutes)
    .bind(story.delay_minutes)
    .bind(enum_list_json(&story.reasons, |r| r.as_str()))
    .bind(enum_list_json(&story.alternatives, |a| a.as_str()))
    .bind(story.cost_effect.map(|c| c.as_str()))
    .bind(story.cost_amount_cents)
    .bind(enum_list_json(&story.tags, |t| t.as_str()))
    .bind(&story.comment)
    .bind(search_text(&story))
    .bind(story.details.as_ref().map(|d| serde_json::to_string(d).unwrap_or_default()))
    .bind(story.extra.door_planned)
    .bind(story.extra.door_actual)
    .bind(story.extra.ride_planned)
    .bind(story.extra.ride_actual)
    .bind(story.extra.wait_planned)
    .bind(story.extra.wait_actual)
    .bind(story.refund.map(|r| r.as_str()))
    .bind(text::place_key(&story.origin))
    .bind(text::place_key(&story.destination))
    .bind(line_keys(&story))
    .execute(&mut *tx)
    .await?;
    adjust_places(&mut tx, &[&story.origin, &story.destination], 1).await?;
    tx.commit().await?;
    state.data_changed();

    let row = fetch_visible(&state, &id).await?.ok_or(ApiError::NotFound)?;
    Ok((StatusCode::CREATED, Json(Created { story: row.into(), edit_token: token })))
}

pub async fn update(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    Path(id): Path<String>,
    headers: HeaderMap,
    JsonBody(request): JsonBody<UpdateRequest>,
) -> ApiResult<Json<Story>> {
    rate_limit(&state, Action::Modify, ip)?;
    let (existing_kind, old_origin, old_destination) = authorize(&state, &id, &headers, true).await?;
    let story = validate::story(&request.story, today())?;
    if story.kind.as_str() != existing_kind {
        return Err(ApiError::validation("kind", "Die Art des Eintrags kann nicht geändert werden."));
    }

    let mut tx = state.pool.begin().await?;
    sqlx::query(
        "UPDATE stories SET updated_at = ?, travel_date = ?, origin = ?, destination = ?, mode = ?, line = ?,
            planned_departure = ?, planned_arrival = ?, actual_arrival = ?, planned_minutes = ?,
            actual_minutes = ?, delay_minutes = ?, reasons = ?, alternatives = ?, cost_effect = ?,
            cost_amount_cents = ?, tags = ?, comment = ?, search_text = ?, details = ?,
            door_planned_minutes = ?, door_actual_minutes = ?, ride_planned_minutes = ?, ride_actual_minutes = ?,
            wait_planned_minutes = ?, wait_actual_minutes = ?, refund = ?, origin_key = ?, destination_key = ?,
            line_keys = ?
         WHERE id = ?",
    )
    .bind(now_rfc3339())
    .bind(&story.date)
    .bind(&story.origin)
    .bind(&story.destination)
    .bind(story.mode.as_str())
    .bind(&story.line)
    .bind(&story.planned_departure)
    .bind(&story.planned_arrival)
    .bind(&story.actual_arrival)
    .bind(story.planned_minutes)
    .bind(story.actual_minutes)
    .bind(story.delay_minutes)
    .bind(enum_list_json(&story.reasons, |r| r.as_str()))
    .bind(enum_list_json(&story.alternatives, |a| a.as_str()))
    .bind(story.cost_effect.map(|c| c.as_str()))
    .bind(story.cost_amount_cents)
    .bind(enum_list_json(&story.tags, |t| t.as_str()))
    .bind(&story.comment)
    .bind(search_text(&story))
    .bind(story.details.as_ref().map(|d| serde_json::to_string(d).unwrap_or_default()))
    .bind(story.extra.door_planned)
    .bind(story.extra.door_actual)
    .bind(story.extra.ride_planned)
    .bind(story.extra.ride_actual)
    .bind(story.extra.wait_planned)
    .bind(story.extra.wait_actual)
    .bind(story.refund.map(|r| r.as_str()))
    .bind(text::place_key(&story.origin))
    .bind(text::place_key(&story.destination))
    .bind(line_keys(&story))
    .bind(&id)
    .execute(&mut *tx)
    .await?;
    adjust_places(&mut tx, &[&old_origin, &old_destination], -1).await?;
    adjust_places(&mut tx, &[&story.origin, &story.destination], 1).await?;
    tx.commit().await?;
    state.data_changed();

    let row = fetch_visible(&state, &id).await?.ok_or(ApiError::NotFound)?;
    Ok(Json(row.into()))
}

pub async fn remove(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> ApiResult<StatusCode> {
    rate_limit(&state, Action::Modify, ip)?;
    // Authors may also delete their story while it is hidden by moderation.
    authorize(&state, &id, &headers, false).await?;
    delete_story(&state, &id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Delete a story with its flags and release its place suggestions.
pub async fn delete_story(state: &AppState, id: &str) -> ApiResult<bool> {
    let mut tx = state.pool.begin().await?;
    let places: Option<(String, String, i64)> =
        sqlx::query_as("DELETE FROM stories WHERE id = ? RETURNING origin, destination, hidden")
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?;
    let Some((origin, destination, hidden)) = places else { return Ok(false) };
    // Hidden stories already released their places when they were hidden.
    if hidden == 0 {
        adjust_places(&mut tx, &[&origin, &destination], -1).await?;
    }
    tx.commit().await?;
    state.data_changed();
    Ok(true)
}

pub async fn flag(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    Path(id): Path<String>,
    JsonBody(request): JsonBody<crate::model::FlagRequest>,
) -> ApiResult<impl IntoResponse> {
    let reason = FlagReason::parse(&request.reason)
        .ok_or_else(|| ApiError::validation("reason", "Bitte wähle einen Grund aus."))?;
    let note = validate::optional_text(Some(&request.note), validate::MAX_FLAG_NOTE, "note")?.unwrap_or_default();
    let (signature, expires) = verify_captcha(&state, request.captcha.as_ref())?;
    rate_limit(&state, Action::Flag, ip)?;
    let Some(story) = fetch_visible(&state, &id).await? else { return Err(ApiError::NotFound) };
    let reporter = captcha::keyed_hash(&state.keys.pseudonym, "flag", &IpKey::flag_group(ip).as_string());

    let mut tx = state.pool.begin().await?;
    consume_captcha(&mut tx, &signature, expires).await?;
    let inserted = sqlx::query(
        "INSERT OR IGNORE INTO flags (story_id, reporter, reason, note, created_at) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&reporter)
    .bind(reason.as_str())
    .bind(&note)
    .bind(now_rfc3339())
    .execute(&mut *tx)
    .await?;
    let mut now_hidden = false;
    if inserted.rows_affected() == 1 {
        // Stories an operator has reviewed are never auto-hidden again.
        let hidden: i64 = sqlx::query_scalar(
            "UPDATE stories SET flag_count = flag_count + 1,
                hidden = CASE WHEN ?1 > 0 AND reviewed = 0 AND flag_count + 1 >= ?1 THEN 1 ELSE hidden END
             WHERE id = ?2 RETURNING hidden",
        )
        .bind(state.config.flag_hide_threshold)
        .bind(&id)
        .fetch_one(&mut *tx)
        .await?;
        now_hidden = hidden != 0;
        if now_hidden {
            adjust_places(&mut tx, &[&story.origin, &story.destination], -1).await?;
        }
    }
    tx.commit().await?;
    if now_hidden {
        state.data_changed();
    }
    // Same answer for repeated flags: do not reveal whether this client flagged before.
    Ok((StatusCode::ACCEPTED, Json(json!({ "ok": true }))))
}

/// Update only the refund status (F1.7), e.g. when the money arrived.
pub async fn set_refund(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    Path(id): Path<String>,
    headers: HeaderMap,
    JsonBody(request): JsonBody<RefundRequest>,
) -> ApiResult<Json<Story>> {
    rate_limit(&state, Action::Modify, ip)?;
    let (kind, _, _) = authorize(&state, &id, &headers, true).await?;
    if kind != "problem" {
        return Err(ApiError::validation("refund", "Eine Erstattung gibt es nur bei Problemen."));
    }
    let refund = validate::refund(request.refund.as_deref())?;
    sqlx::query("UPDATE stories SET refund = ?, updated_at = ? WHERE id = ?")
        .bind(refund.map(|r| r.as_str()))
        .bind(now_rfc3339())
        .bind(&id)
        .execute(&state.pool)
        .await?;
    state.data_changed();
    let row = fetch_visible(&state, &id).await?.ok_or(ApiError::NotFound)?;
    Ok(Json(row.into()))
}

/// Check an edit token without changing anything (edit link export, V10).
pub async fn check_token(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> ApiResult<StatusCode> {
    rate_limit(&state, Action::Modify, ip)?;
    authorize(&state, &id, &headers, false).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Verify a proof-of-work solution; returns its (canonical) signature and expiry.
fn verify_captcha(state: &AppState, solution: Option<&crate::model::CaptchaSolution>) -> ApiResult<(String, i64)> {
    let solution = solution.ok_or(ApiError::CaptchaInvalid)?;
    let expires = captcha::verify(&state.keys.captcha, solution, now_unix()).map_err(|_| ApiError::CaptchaInvalid)?;
    Ok((solution.signature.clone(), expires))
}

/// Mark a challenge as used (single use), inside the caller's transaction.
async fn consume_captcha(conn: &mut SqliteConnection, signature: &str, expires: i64) -> ApiResult<()> {
    let consumed = sqlx::query("INSERT OR IGNORE INTO used_challenges (signature, expires_at) VALUES (?, ?)")
        .bind(signature)
        .bind(expires)
        .execute(&mut *conn)
        .await?;
    if consumed.rows_affected() == 0 { Err(ApiError::CaptchaInvalid) } else { Ok(()) }
}

/// Check the edit token. Returns the story's kind, origin and destination.
async fn authorize(
    state: &AppState,
    id: &str,
    headers: &HeaderMap,
    visible_only: bool,
) -> ApiResult<(String, String, String)> {
    let token = headers
        .get("x-edit-token")
        .and_then(|v| v.to_str().ok())
        .filter(|t| !t.is_empty() && t.len() <= 100)
        .ok_or(ApiError::Forbidden)?;
    let row: Option<(String, String, String, String, i64)> =
        sqlx::query_as("SELECT kind, origin, destination, edit_token_hash, hidden FROM stories WHERE id = ?")
            .bind(id)
            .fetch_optional(&state.pool)
            .await?;
    let (kind, origin, destination, stored_hash, hidden) = row.ok_or(ApiError::NotFound)?;
    if visible_only && hidden != 0 {
        return Err(ApiError::NotFound);
    }
    let given_hash = hash_token(token);
    if !bool::from(given_hash.as_bytes().ct_eq(stored_hash.as_bytes())) {
        return Err(ApiError::Forbidden);
    }
    Ok((kind, origin, destination))
}

async fn fetch_visible(state: &AppState, id: &str) -> ApiResult<Option<StoryRow>> {
    if id.len() > 32 {
        return Ok(None);
    }
    let sql = format!("SELECT {STORY_COLUMNS} FROM stories WHERE id = ? AND hidden = 0");
    Ok(sqlx::query_as::<_, StoryRow>(sqlx::AssertSqlSafe(sql)).bind(id).fetch_optional(&state.pool).await?)
}

/// Count place usage for suggestions; unused user-entered places are removed.
pub(crate) async fn adjust_places(conn: &mut SqliteConnection, names: &[&str], delta: i64) -> ApiResult<()> {
    // A story counts once per place, even if origin and destination are equal.
    let mut unique: Vec<&str> = names.to_vec();
    unique.sort_unstable();
    unique.dedup();
    for name in unique {
        sqlx::query(
            "INSERT INTO places (name, folded, uses) VALUES (?1, ?2, MAX(?3, 0))
             ON CONFLICT (name) DO UPDATE SET uses = MAX(uses + ?3, 0)",
        )
        .bind(name)
        .bind(text::fold(name))
        .bind(delta)
        .execute(&mut *conn)
        .await?;
    }
    sqlx::query("DELETE FROM places WHERE builtin = 0 AND uses = 0").execute(&mut *conn).await?;
    Ok(())
}

/// Folded text for full-text search: places, lines (also of the legs) and the comment.
fn search_text(story: &NewStory) -> String {
    let mut parts: Vec<&str> = vec![&story.origin, &story.destination, story.line.as_deref().unwrap_or_default()];
    if let Some(details) = &story.details {
        for leg in details.planned.legs.iter().chain(&details.actual.legs) {
            parts.extend([&leg.line, &leg.from, &leg.to].into_iter().flatten().map(String::as_str));
        }
    }
    parts.push(&story.comment);
    text::fold(&parts.join(" "))
}

/// Line keys of the story's line and of all public transport legs (JSON array).
pub(crate) fn line_keys(story: &NewStory) -> String {
    let mut keys: Vec<String> = Vec::new();
    let mut add = |line: Option<&str>| {
        if let Some(key) = line.map(text::line_key).filter(|k| !k.is_empty())
            && !keys.contains(&key)
        {
            keys.push(key);
        }
    };
    add(story.line.as_deref());
    if let Some(details) = &story.details {
        for leg in details.planned.legs.iter().chain(&details.actual.legs) {
            if LegMode::parse(&leg.mode).is_some_and(LegMode::is_transit) {
                add(leg.line.as_deref());
            }
        }
    }
    serde_json::to_string(&keys).unwrap_or_else(|_| "[]".into())
}

fn today() -> time::Date {
    OffsetDateTime::now_utc().date()
}

const ID_ALPHABET: &[u8] = b"abcdefghijkmnopqrstuvwxyz23456789";

fn new_id() -> String {
    let mut rng = rand::rng();
    (0..12).map(|_| ID_ALPHABET[rng.random_range(0..ID_ALPHABET.len())] as char).collect()
}

fn new_edit_token() -> (String, String) {
    let mut bytes = [0u8; 32];
    rand::rng().fill_bytes(&mut bytes);
    let token = URL_SAFE_NO_PAD.encode(bytes);
    let hash = hash_token(&token);
    (token, hash)
}

fn hash_token(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}

fn encode_cursor(created_at: &str, id: &str) -> String {
    URL_SAFE_NO_PAD.encode(format!("{created_at}|{id}"))
}

fn decode_cursor(cursor: &str) -> Option<(String, String)> {
    if cursor.len() > 200 {
        return None;
    }
    let raw = String::from_utf8(URL_SAFE_NO_PAD.decode(cursor).ok()?).ok()?;
    let (created_at, id) = raw.split_once('|')?;
    Some((created_at.to_owned(), id.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursor_round_trip() {
        let c = encode_cursor("2026-12-11T10:00:00.000Z", "abc");
        assert_eq!(decode_cursor(&c), Some(("2026-12-11T10:00:00.000Z".into(), "abc".into())));
        assert_eq!(decode_cursor("!!!"), None);
    }

    #[test]
    fn ids_and_tokens() {
        let id = new_id();
        assert_eq!(id.len(), 12);
        assert!(id.bytes().all(|b| ID_ALPHABET.contains(&b)));
        let (token, hash) = new_edit_token();
        assert_eq!(token.len(), 43);
        assert_eq!(hash, hash_token(&token));
    }
}
