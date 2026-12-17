//! Raw data export (`/api/export.json`, `/api/export.csv`): all visible stories matching
//! the filter, uncut. JSON is lossless (the API `Story` object); CSV is one row per story
//! for spreadsheets. See docs/api.md.

use axum::{
    extract::{Query, State},
    http::{HeaderValue, header},
    response::{IntoResponse, Response},
};
use serde::Serialize;
use sqlx::{QueryBuilder, Sqlite};

use super::rate_limit;
use crate::{
    AppState,
    client_ip::ClientIp,
    error::{ApiError, ApiResult},
    filter::{Filter, FilterQuery},
    model::{STORY_COLUMNS, Section, Story, StoryRow},
    now_rfc3339,
    ratelimit::Action,
};

/// CSV column names, in order (see `csv_row`).
const CSV_COLUMNS: &[&str] = &[
    "id",
    "kind",
    "created_at",
    "updated_at",
    "date",
    "origin",
    "destination",
    "mode",
    "line",
    "planned_departure",
    "planned_arrival",
    "actual_arrival",
    "planned_minutes",
    "actual_minutes",
    "delay_minutes",
    "reasons",
    "alternatives",
    "cost_effect",
    "cost_amount_cents",
    "refund",
    "tags",
    "comment",
    "door_planned_minutes",
    "door_actual_minutes",
    "ride_planned_minutes",
    "ride_actual_minutes",
    "wait_planned_minutes",
    "wait_actual_minutes",
    "planned_start",
    "planned_end",
    "planned_legs",
    "actual_start",
    "actual_end",
    "actual_legs",
];

#[derive(Serialize)]
struct FilterInfo<'a> {
    from: Option<&'a str>,
    to: Option<&'a str>,
    place: Option<&'a str>,
    line: Option<&'a str>,
}

#[derive(Serialize)]
struct JsonExport<'a> {
    source: &'static str,
    note: &'static str,
    generated_at: String,
    filter: FilterInfo<'a>,
    count: usize,
    stories: &'a [Story],
}

/// All visible stories matching the filter, newest travel date first.
async fn load(state: &AppState, ip: std::net::IpAddr, query: &FilterQuery) -> ApiResult<(Filter, Vec<Story>)> {
    let filter = Filter::parse(query)?;
    rate_limit(state, Action::Export, ip)?;
    let mut sql = QueryBuilder::<Sqlite>::new(format!("SELECT {STORY_COLUMNS} FROM stories WHERE hidden = 0"));
    filter.push_sql(&mut sql);
    sql.push(" ORDER BY travel_date DESC, created_at DESC, id DESC");
    let rows: Vec<StoryRow> = sql.build_query_as().fetch_all(&state.pool).await?;
    Ok((filter, rows.into_iter().map(Story::from).collect()))
}

fn download(body: Vec<u8>, content_type: &'static str, extension: &str) -> Response {
    let today = time::OffsetDateTime::now_utc().date();
    let filename = format!(
        "attachment; filename=\"bahnstory-daten-{:04}-{:02}-{:02}.{extension}\"",
        today.year(),
        u8::from(today.month()),
        today.day()
    );
    let mut response = body.into_response();
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
    headers.insert(header::CONTENT_DISPOSITION, HeaderValue::from_str(&filename).expect("ascii header"));
    response
}

/// `GET /api/export.json`
pub async fn json(State(state): State<AppState>, ClientIp(ip): ClientIp, Query(query): Query<FilterQuery>) -> ApiResult<Response> {
    let (filter, stories) = load(&state, ip, &query).await?;
    let export = JsonExport {
        source: "bahnstory",
        note: "Selbst gemeldet, nicht überprüft.",
        generated_at: now_rfc3339(),
        filter: FilterInfo {
            from: filter.from.as_deref(),
            to: filter.to.as_deref(),
            place: filter.place.as_deref(),
            line: filter.line.as_deref(),
        },
        count: stories.len(),
        stories: &stories,
    };
    let body = serde_json::to_vec_pretty(&export).map_err(|e| ApiError::Internal(e.into()))?;
    Ok(download(body, "application/json", "json"))
}

/// `GET /api/export.csv`: semicolon-separated UTF-8 with BOM, so that spreadsheet programs
/// with German settings open it directly.
pub async fn csv(State(state): State<AppState>, ClientIp(ip): ClientIp, Query(query): Query<FilterQuery>) -> ApiResult<Response> {
    let (_, stories) = load(&state, ip, &query).await?;
    let body = to_csv(&stories).map_err(ApiError::Internal)?;
    Ok(download(body, "text/csv; charset=utf-8", "csv"))
}

fn to_csv(stories: &[Story]) -> anyhow::Result<Vec<u8>> {
    let mut out = "\u{feff}".as_bytes().to_vec();
    {
        let mut writer = csv::WriterBuilder::new().delimiter(b';').from_writer(&mut out);
        writer.write_record(CSV_COLUMNS)?;
        for story in stories {
            writer.write_record(csv_row(story))?;
        }
        writer.flush()?;
    }
    Ok(out)
}

fn csv_row(s: &Story) -> Vec<String> {
    let text = |v: &str| safe_cell(v);
    let opt = |v: &Option<String>| v.as_deref().map(safe_cell).unwrap_or_default();
    let num = |v: Option<i64>| v.map(|n| n.to_string()).unwrap_or_default();
    let list = |v: &[String]| safe_cell(&v.join("|"));
    let empty = Section::default();
    let (planned, actual) = s.details.as_ref().map_or((&empty, &empty), |d| (&d.planned, &d.actual));
    let row = vec![
        text(&s.id),
        text(&s.kind),
        text(&s.created_at),
        opt(&s.updated_at),
        text(&s.date),
        text(&s.origin),
        text(&s.destination),
        text(&s.mode),
        opt(&s.line),
        opt(&s.planned_departure),
        opt(&s.planned_arrival),
        opt(&s.actual_arrival),
        num(s.planned_minutes),
        num(s.actual_minutes),
        num(s.delay_minutes),
        list(&s.reasons),
        list(&s.alternatives),
        opt(&s.cost_effect),
        num(s.cost_amount_cents),
        opt(&s.refund),
        list(&s.tags),
        text(&s.comment),
        num(s.door_planned_minutes),
        num(s.door_actual_minutes),
        num(s.ride_planned_minutes),
        num(s.ride_actual_minutes),
        num(s.wait_planned_minutes),
        num(s.wait_actual_minutes),
        opt(&planned.start),
        opt(&planned.end),
        safe_cell(&legs(planned)),
        opt(&actual.start),
        opt(&actual.end),
        safe_cell(&legs(actual)),
    ];
    debug_assert_eq!(row.len(), CSV_COLUMNS.len());
    row
}

/// Legs as one readable cell: `regional RE 5: Köln Hbf 07:58 → Bonn Hbf 08:20 [delayed] | …`.
fn legs(section: &Section) -> String {
    section
        .legs
        .iter()
        .map(|leg| {
            let join = |parts: [Option<&str>; 2]| parts.into_iter().flatten().collect::<Vec<_>>().join(" ");
            let name = join([Some(leg.mode.as_str()), leg.line.as_deref()]);
            let from = join([leg.from.as_deref(), leg.departure.as_deref()]);
            let to = join([leg.to.as_deref(), leg.arrival.as_deref()]);
            let route = if from.is_empty() && to.is_empty() {
                String::new()
            } else {
                format!(": {} → {}", if from.is_empty() { "?" } else { &from }, if to.is_empty() { "?" } else { &to })
            };
            let status = leg.status.as_deref().map(|s| format!(" [{s}]")).unwrap_or_default();
            format!("{name}{route}{status}")
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

/// Text written by travellers must not be run as a formula by spreadsheet programs
/// (CSV injection): cells starting with `=`, `+`, `-`, `@`, tab or CR get a leading `'`.
fn safe_cell(value: &str) -> String {
    if value.starts_with(['=', '+', '-', '@', '\t', '\r']) { format!("'{value}") } else { value.to_owned() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Leg;

    #[test]
    fn csv_cells() {
        assert_eq!(safe_cell("=HYPERLINK(\"x\")"), "'=HYPERLINK(\"x\")");
        assert_eq!(safe_cell("-- Zug fiel aus"), "'-- Zug fiel aus");
        assert_eq!(safe_cell("Köln Hbf"), "Köln Hbf");
        let section = Section {
            start: Some("07:40".into()),
            end: None,
            legs: vec![
                Leg {
                    mode: "regional".into(),
                    line: Some("RE 5".into()),
                    from: Some("Köln Hbf".into()),
                    departure: Some("07:58".into()),
                    to: Some("Bonn Hbf".into()),
                    arrival: Some("08:20".into()),
                    status: Some("cancelled".into()),
                },
                Leg { mode: "walk".into(), line: None, from: None, departure: None, to: Some("Uni".into()), arrival: None, status: None },
            ],
        };
        assert_eq!(legs(&section), "regional RE 5: Köln Hbf 07:58 → Bonn Hbf 08:20 [cancelled] | walk: ? → Uni");
    }
}
