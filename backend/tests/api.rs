//! API integration tests: the full router against a temporary SQLite database.

use std::{path::PathBuf, time::Duration};

use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
    response::Response,
};
use bahnstory::{
    AppState, app, captcha,
    config::{Config, Operator, default_rate_limits},
    db,
    ratelimit::{Action, Rule},
};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

struct TestApp {
    router: Router,
    dir: PathBuf,
    pool: sqlx::SqlitePool,
}

impl Drop for TestApp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn base_config(dir: &std::path::Path) -> Config {
    Config {
        bind: "127.0.0.1:0".parse().unwrap(),
        database_path: dir.join("test.db"),
        static_dir: dir.join("static"),
        trust_proxy: true,
        admin_token: None,
        secret: None,
        captcha_max_number: 1_000,
        captcha_ttl: Duration::from_secs(600),
        flag_hide_threshold: 2,
        operator: Operator { name: "Test".into(), ..Default::default() },
        rate_limits: [
            Action::Create,
            Action::Modify,
            Action::Flag,
            Action::Challenge,
            Action::Admin,
            Action::Search,
            Action::Report,
            Action::Export,
        ]
        .into_iter()
        .map(|a| (a, Rule::unlimited()))
        .collect(),
        rate_limit_scale: 1.0,
    }
}

async fn setup_with(change: impl FnOnce(&mut Config)) -> TestApp {
    let dir = std::env::temp_dir().join(format!("bahnstory-test-{}", rand_suffix()));
    std::fs::create_dir_all(dir.join("static/assets")).unwrap();
    std::fs::write(dir.join("static/index.html"), "<!doctype html><title>bahnstory</title>").unwrap();
    std::fs::write(dir.join("static/assets/app-123.js"), "console.log(1)").unwrap();
    let mut config = base_config(&dir);
    change(&mut config);
    let pool = db::connect(&config.database_path).await.unwrap();
    let state = AppState::new(config, pool.clone()).await.unwrap();
    TestApp { router: app(state), dir, pool }
}

async fn setup() -> TestApp {
    setup_with(|_| {}).await
}

fn rand_suffix() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    format!("{}-{}", std::process::id(), COUNTER.fetch_add(1, Ordering::Relaxed))
}

impl TestApp {
    fn pool(&self) -> sqlx::SqlitePool {
        self.pool.clone()
    }

    async fn call(&self, method: Method, uri: &str, body: Option<Value>, headers: &[(&str, &str)]) -> Response {
        let mut request = Request::builder().method(method).uri(uri);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        let request = match body {
            Some(body) => request.header(header::CONTENT_TYPE, "application/json").body(Body::from(body.to_string())),
            None => request.body(Body::empty()),
        }
        .unwrap();
        self.router.clone().oneshot(request).await.unwrap()
    }

    async fn json(&self, method: Method, uri: &str, body: Option<Value>, headers: &[(&str, &str)]) -> (StatusCode, Value) {
        let response = self.call(method, uri, body, headers).await;
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let value = if bytes.is_empty() { Value::Null } else { serde_json::from_slice(&bytes).unwrap_or(Value::Null) };
        (status, value)
    }

    async fn solved_captcha(&self) -> Value {
        let (status, c) = self.json(Method::GET, "/api/challenge", None, &[]).await;
        assert_eq!(status, StatusCode::OK);
        let challenge = captcha::Challenge {
            algorithm: "SHA-256",
            challenge: c["challenge"].as_str().unwrap().into(),
            salt: c["salt"].as_str().unwrap().into(),
            max_number: c["max_number"].as_u64().unwrap(),
            signature: c["signature"].as_str().unwrap().into(),
            expires: c["expires"].as_i64().unwrap(),
        };
        serde_json::to_value(captcha::solve(&challenge).unwrap()).unwrap()
    }

    /// Flag a story from `ip` with a solved captcha.
    async fn flag(&self, id: &str, reason: &str, ip: &str) -> StatusCode {
        let captcha = self.solved_captcha().await;
        let body = json!({ "reason": reason, "note": "Beleidigung", "captcha": captcha });
        self.json(Method::POST, &format!("/api/stories/{id}/flag"), Some(body), &[("x-forwarded-for", ip)]).await.0
    }

    /// Create a story; returns (id, edit token).
    async fn create(&self, story: Value, ip: &str) -> (String, String) {
        let captcha = self.solved_captcha().await;
        let (status, body) = self
            .json(Method::POST, "/api/stories", Some(json!({ "story": story, "captcha": captcha, "website": "" })), &[(
                "x-forwarded-for",
                ip,
            )])
            .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        (body["story"]["id"].as_str().unwrap().into(), body["edit_token"].as_str().unwrap().into())
    }
}

fn problem() -> Value {
    json!({
        "kind": "problem",
        "date": "2026-12-01",
        "origin": "Köln Hbf",
        "destination": "Bonn Hbf",
        "mode": "regional",
        "line": "RE 5",
        "planned_departure": "07:58",
        "planned_arrival": "08:20",
        "actual_arrival": "09:06",
        "reasons": ["delay", "missed_connection"],
        "alternatives": ["rail_replacement"],
        "cost_effect": "more",
        "cost_amount_cents": 1250,
        "comment": "Ersatzbus kam spät."
    })
}

fn positive() -> Value {
    json!({
        "kind": "positive",
        "date": "2026-12-02",
        "origin": "Hamburg",
        "destination": "Lübeck",
        "mode": "regional",
        "tags": ["friendly_staff", "on_time"],
        "comment": "Danke!"
    })
}

#[tokio::test]
async fn create_read_update_delete() {
    let app = setup().await;
    let (id, token) = app.create(problem(), "198.51.100.1").await;

    let (status, story) = app.json(Method::GET, &format!("/api/stories/{id}"), None, &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(story["delay_minutes"], 46);
    assert_eq!(story["planned_minutes"], 22);
    assert_eq!(story["actual_minutes"], 68);
    assert_eq!(story["reasons"], json!(["delay", "missed_connection"]));
    assert!(story.get("edit_token").is_none() && story.get("edit_token_hash").is_none());

    // wrong or missing token
    let mut changed = problem();
    changed["actual_arrival"] = json!("08:30");
    let body = json!({ "story": changed });
    let (status, _) = app.json(Method::PUT, &format!("/api/stories/{id}"), Some(body.clone()), &[("x-edit-token", "nope")]).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = app.json(Method::PUT, &format!("/api/stories/{id}"), Some(body.clone()), &[]).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, updated) =
        app.json(Method::PUT, &format!("/api/stories/{id}"), Some(body), &[("x-edit-token", &token)]).await;
    assert_eq!(status, StatusCode::OK, "{updated}");
    assert_eq!(updated["delay_minutes"], 10);
    assert!(updated["updated_at"].is_string());

    // kind cannot change
    let (status, err) = app
        .json(Method::PUT, &format!("/api/stories/{id}"), Some(json!({ "story": positive() })), &[("x-edit-token", &token)])
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(err["field"], "kind");

    let (status, _) = app.json(Method::DELETE, &format!("/api/stories/{id}"), None, &[("x-edit-token", "wrong")]).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = app.json(Method::DELETE, &format!("/api/stories/{id}"), None, &[("x-edit-token", &token)]).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, err) = app.json(Method::GET, &format!("/api/stories/{id}"), None, &[]).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(err["error"], "not_found");
}

#[tokio::test]
async fn captcha_and_honeypot() {
    let app = setup().await;
    // missing captcha
    let (status, err) = app.json(Method::POST, "/api/stories", Some(json!({ "story": problem() })), &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(err["error"], "captcha_invalid");

    // wrong number
    let mut captcha = app.solved_captcha().await;
    captcha["number"] = json!(captcha["number"].as_u64().unwrap() + 1);
    let (status, _) =
        app.json(Method::POST, "/api/stories", Some(json!({ "story": problem(), "captcha": captcha })), &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // replay
    let captcha = app.solved_captcha().await;
    let body = json!({ "story": problem(), "captcha": captcha });
    let (status, _) = app.json(Method::POST, "/api/stories", Some(body.clone()), &[]).await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, err) = app.json(Method::POST, "/api/stories", Some(body), &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(err["error"], "captcha_invalid");

    // replay with a differently cased signature
    let captcha = app.solved_captcha().await;
    let (status, _) = app.json(Method::POST, "/api/stories", Some(json!({ "story": problem(), "captcha": captcha.clone() })), &[]).await;
    assert_eq!(status, StatusCode::CREATED);
    let mut upper = captcha;
    upper["signature"] = json!(upper["signature"].as_str().unwrap().to_uppercase());
    let (status, _) = app.json(Method::POST, "/api/stories", Some(json!({ "story": problem(), "captcha": upper })), &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // honeypot
    let captcha = app.solved_captcha().await;
    let (status, _) = app
        .json(Method::POST, "/api/stories", Some(json!({ "story": problem(), "captcha": captcha, "website": "spam" })), &[])
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // malformed JSON
    let response = app
        .router
        .clone()
        .oneshot(
            Request::post("/api/stories")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from("{not json"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn validation_errors_name_the_field() {
    let app = setup().await;
    let mut story = problem();
    story["reasons"] = json!([]);
    let captcha = app.solved_captcha().await;
    let (status, err) = app.json(Method::POST, "/api/stories", Some(json!({ "story": story, "captcha": captcha })), &[]).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(err["error"], "validation");
    assert_eq!(err["field"], "reasons");
    assert!(err["message"].as_str().unwrap().contains("passiert"));
}

#[tokio::test]
async fn list_filter_search_and_pagination() {
    let app = setup().await;
    for i in 0..5 {
        let mut story = problem();
        story["comment"] = json!(format!("Nummer {i}"));
        app.create(story, "198.51.100.2").await;
    }
    app.create(positive(), "198.51.100.2").await;

    let (_, page) = app.json(Method::GET, "/api/stories?limit=4", None, &[]).await;
    assert_eq!(page["items"].as_array().unwrap().len(), 4);
    assert_eq!(page["items"][0]["kind"], "positive", "newest first");
    let cursor = page["next_cursor"].as_str().unwrap().to_owned();
    let (_, page2) = app.json(Method::GET, &format!("/api/stories?limit=4&cursor={cursor}"), None, &[]).await;
    assert_eq!(page2["items"].as_array().unwrap().len(), 2);
    assert!(page2["next_cursor"].is_null());
    let ids: Vec<&str> = page["items"].as_array().unwrap().iter().chain(page2["items"].as_array().unwrap()).map(|s| s["id"].as_str().unwrap()).collect();
    let mut unique = ids.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), 6);

    let (_, positives) = app.json(Method::GET, "/api/stories?kind=positive", None, &[]).await;
    assert_eq!(positives["items"].as_array().unwrap().len(), 1);

    // case- and umlaut-insensitive search, multiple words
    for q in ["koeln", "KÖLN", "köln%20nummer%203", "re%205"] {
        let (_, found) = app.json(Method::GET, &format!("/api/stories?q={q}"), None, &[]).await;
        assert!(!found["items"].as_array().unwrap().is_empty(), "{q}");
    }
    let (_, found) = app.json(Method::GET, "/api/stories?q=nummer%203", None, &[]).await;
    assert_eq!(found["items"].as_array().unwrap().len(), 1);
    let (_, none) = app.json(Method::GET, "/api/stories?q=%25", None, &[]).await;
    assert_eq!(none["items"].as_array().unwrap().len(), 0, "LIKE wildcards are escaped");

    let (status, _) = app.json(Method::GET, "/api/stories?kind=evil", None, &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app.json(Method::GET, "/api/stories?cursor=@@@", None, &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn stats_count_visible_stories() {
    let app = setup().await;
    app.create(problem(), "198.51.100.3").await; // +46 min, +12.50 €
    let mut cancelled = problem();
    cancelled["reasons"] = json!(["cancelled"]);
    cancelled["alternatives"] = json!(["taxi"]);
    cancelled["actual_arrival"] = json!("08:30"); // +10 min
    cancelled["cost_amount_cents"] = json!(4000);
    app.create(cancelled, "198.51.100.3").await;
    let mut gave_up = problem();
    gave_up["alternatives"] = json!(["none"]);
    gave_up["actual_arrival"] = Value::Null;
    gave_up["cost_effect"] = json!("less");
    gave_up["cost_amount_cents"] = json!(250);
    app.create(gave_up, "198.51.100.3").await;
    app.create(positive(), "198.51.100.3").await;

    let (status, stats) = app.json(Method::GET, "/api/stats", None, &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(stats["problems"], 3);
    assert_eq!(stats["positives"], 1);
    assert_eq!(stats["delay"]["avg_minutes"], 28.0);
    assert_eq!(stats["delay"]["total_minutes"], 56);
    assert_eq!(stats["costs"]["extra_cents"], 1250 + 4000);
    assert_eq!(stats["costs"]["balance_cents"], 1250 + 4000 - 250);
    // rail replacement (story 1) and cancellation (story 2)
    assert_eq!(stats["cancelled"], 2);
    assert_eq!(stats["door"]["avg_planned"], 22.0);
    assert_eq!(stats["door"]["avg_actual"], 50.0);
    assert_eq!(stats["reasons"][0], json!({ "key": "delay", "count": 2 }));
    assert_eq!(stats["tags"].as_array().unwrap().len(), 2);
    assert_eq!(stats["places"][0]["name"], "Bonn");
    assert_eq!(stats["lines_by_delay"][0]["name"], "RE 5");

    // filtered stats
    let (_, filtered) = app.json(Method::GET, "/api/stats?place=Hamburg%20Hbf", None, &[]).await;
    assert_eq!((filtered["problems"].as_i64(), filtered["positives"].as_i64()), (Some(0), Some(1)));
    let (status, _) = app.json(Method::GET, "/api/stats?from=2026-02-30", None, &[]).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn details_refund_and_token_check() {
    let app = setup().await;
    let mut story = problem();
    story["refund"] = json!("claimed");
    story["details"] = json!({
        "planned": { "start": "07:40", "end": "08:35", "legs": [
            { "mode": "regional", "line": "RE 5", "from": "Köln Hbf", "departure": "07:58", "to": "Bonn Hbf", "arrival": "08:20", "status": "cancelled" },
            { "mode": "bus", "line": "Bus 610", "from": "Bonn Hbf", "departure": "08:25", "to": "Poppelsdorf", "arrival": "08:31" }
        ]},
        "actual": { "end": "09:20", "legs": [
            { "mode": "rail_replacement", "line": "SEV RE 5", "from": "Köln Hbf", "departure": "08:15", "to": "Bonn Hbf", "arrival": "09:06" },
            { "mode": "walk", "from": "Bonn Hbf", "departure": "09:06", "to": "Poppelsdorf", "arrival": "09:20" }
        ]}
    });
    let (id, token) = app.create(story, "198.51.100.20").await;
    let (_, saved) = app.json(Method::GET, &format!("/api/stories/{id}"), None, &[]).await;
    assert_eq!(saved["refund"], "claimed");
    assert_eq!(saved["details"]["planned"]["legs"][0]["status"], "cancelled");
    assert_eq!(saved["door_planned_minutes"], 55);
    assert_eq!(saved["door_actual_minutes"], 100);
    assert_eq!(saved["ride_planned_minutes"], 28);
    assert_eq!(saved["ride_actual_minutes"], 51, "walking is not ride time");
    assert_eq!(saved["wait_planned_minutes"], 5);
    assert_eq!(saved["wait_actual_minutes"], 0);

    // the leg lines are searchable and filterable
    let (_, page) = app.json(Method::GET, "/api/stories?q=poppelsdorf", None, &[]).await;
    assert_eq!(page["total"], 1);
    let (_, page) = app.json(Method::GET, "/api/stories?line=bus610", None, &[]).await;
    assert_eq!(page["total"], 1);

    // refund update by the author only
    let uri = format!("/api/stories/{id}/refund");
    let (status, _) = app.json(Method::PATCH, &uri, Some(json!({ "refund": "refunded" })), &[]).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, updated) = app.json(Method::PATCH, &uri, Some(json!({ "refund": "refunded" })), &[("x-edit-token", &token)]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["refund"], "refunded");
    let (status, _) = app.json(Method::PATCH, &uri, Some(json!({ "refund": "soon" })), &[("x-edit-token", &token)]).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (_, stats) = app.json(Method::GET, "/api/stats", None, &[]).await;
    assert_eq!(stats["costs"]["refunded_cents"], 1250, "cache invalidated by the refund update");
    assert_eq!(stats["lines_by_cancellation"][0]["name"], "RE 5");

    // token check for the edit link export
    let check = format!("/api/stories/{id}/token-check");
    assert_eq!(app.json(Method::POST, &check, None, &[("x-edit-token", &token)]).await.0, StatusCode::NO_CONTENT);
    assert_eq!(app.json(Method::POST, &check, None, &[("x-edit-token", "wrong")]).await.0, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn filters_and_full_text_search() {
    let app = setup().await;
    let mut early = problem();
    early["date"] = json!("2026-01-15");
    early["origin"] = json!("Aachen Hbf");
    early["line"] = json!("RE 1");
    early["comment"] = json!("Weichenstörung bei Düren");
    app.create(early, "198.51.100.21").await;
    app.create(problem(), "198.51.100.21").await;
    app.create(positive(), "198.51.100.21").await;

    let total = |page: &Value| page["total"].as_i64().unwrap();
    let (_, page) = app.json(Method::GET, "/api/stories?from=2026-12-01&to=2026-12-31", None, &[]).await;
    assert_eq!(total(&page), 2);
    let (_, page) = app.json(Method::GET, "/api/stories?place=K%C3%B6ln", None, &[]).await;
    assert_eq!(total(&page), 1, "Köln matches Köln Hbf");
    let (_, page) = app.json(Method::GET, "/api/stories?line=re1", None, &[]).await;
    assert_eq!(total(&page), 1);
    // FTS (3+ chars), umlaut folding and short words
    let (_, page) = app.json(Method::GET, "/api/stories?q=weichenst%C3%B6rung%20dueren", None, &[]).await;
    assert_eq!(total(&page), 1);
    let (_, page) = app.json(Method::GET, "/api/stories?q=re", None, &[]).await;
    assert_eq!(total(&page), 2);
    let (_, page) = app.json(Method::GET, "/api/stories?q=%22%20OR%20", None, &[]).await;
    assert_eq!(total(&page), 0, "FTS syntax is quoted");
    // pagination: total only on the first page
    let (_, page) = app.json(Method::GET, "/api/stories?limit=1", None, &[]).await;
    assert_eq!(total(&page), 3);
    let cursor = page["next_cursor"].as_str().unwrap().to_owned();
    let (_, page) = app.json(Method::GET, &format!("/api/stories?limit=1&cursor={cursor}"), None, &[]).await;
    assert!(page.get("total").is_none());
    let (status, _) = app.json(Method::GET, "/api/stories?limit=abc", None, &[]).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn pdf_report() {
    let app = setup().await;
    let (empty_status, _) = {
        let response = app.call(Method::GET, "/api/report.pdf", None, &[]).await;
        (response.status(), ())
    };
    assert_eq!(empty_status, StatusCode::OK, "empty report renders");
    for i in 0..3 {
        let mut story = problem();
        story["comment"] = json!(format!("Kommentar {i}: {}\n\nZweiter Absatz.", "Der Zug stand lange vor dem Bahnhof. ".repeat(8)));
        app.create(story, "198.51.100.22").await;
    }
    // full details, no comment, did not travel
    let mut story = problem();
    story["comment"] = json!("");
    story["refund"] = json!("claimed");
    story["details"] = json!({
        "planned": { "start": "07:40", "end": "08:35", "legs": [
            { "mode": "regional", "line": "RE 5", "from": "Köln Hbf", "departure": "07:58", "to": "Bonn Hbf", "arrival": "08:20", "status": "cancelled" },
            { "mode": "bus", "line": "Bus 610", "from": "Bonn Hbf", "departure": "08:25", "to": "Poppelsdorf", "arrival": "08:31" }
        ]},
        "actual": { "end": "09:20", "legs": [
            { "mode": "rail_replacement", "line": "SEV RE 5", "from": "Köln Hbf", "departure": "08:15", "to": "Bonn Hbf", "arrival": "09:06" },
            { "mode": "walk", "from": "Bonn Hbf", "departure": "09:06", "to": "Poppelsdorf", "arrival": "09:20" }
        ]}
    });
    app.create(story, "198.51.100.22").await;
    let mut story = problem();
    story["alternatives"] = json!(["none"]);
    story["actual_arrival"] = json!(null);
    story["cost_effect"] = json!("same");
    story["cost_amount_cents"] = json!(null);
    app.create(story, "198.51.100.22").await;
    app.create(positive(), "198.51.100.22").await;
    let response = app.call(Method::GET, "/api/report.pdf?place=Bonn", None, &[]).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()[header::CONTENT_TYPE], "application/pdf");
    assert!(response.headers()[header::CONTENT_DISPOSITION].to_str().unwrap().starts_with("attachment; filename=\"bahnstory-bericht-"));
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    assert!(bytes.starts_with(b"%PDF-"), "is a PDF");
    assert!(bytes.len() > 10_000);
    // Set BAHNSTORY_TEST_PDF=/path/report.pdf to look at the result.
    if let Ok(path) = std::env::var("BAHNSTORY_TEST_PDF") {
        std::fs::write(path, &bytes).unwrap();
    }
    let response = app.call(Method::GET, "/api/report.pdf?to=2020-13-01", None, &[]).await;
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn raw_data_export() {
    let app = setup().await;
    let mut story = problem();
    story["comment"] = json!("=HYPERLINK(\"http://example.invalid\")\nZweite Zeile; mit Semikolon");
    story["details"] = json!({
        "planned": { "start": "07:40", "legs": [
            { "mode": "regional", "line": "RE 5", "from": "Köln Hbf", "departure": "07:58", "to": "Bonn Hbf", "arrival": "08:20", "status": "cancelled" }
        ]},
        "actual": { "legs": [] }
    });
    let (id, _) = app.create(story, "198.51.100.23").await;
    app.create(positive(), "198.51.100.23").await;

    // JSON: lossless API objects plus metadata
    let response = app.call(Method::GET, "/api/export.json", None, &[]).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()[header::CONTENT_TYPE], "application/json");
    assert!(response.headers()[header::CONTENT_DISPOSITION].to_str().unwrap().contains("bahnstory-daten-"));
    let body: Value = serde_json::from_slice(&response.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(body["count"], 2);
    let (_, single) = app.json(Method::GET, &format!("/api/stories/{id}"), None, &[]).await;
    let exported = body["stories"].as_array().unwrap().iter().find(|s| s["id"] == json!(id)).unwrap();
    assert_eq!(exported, &single, "same object as the API");
    assert!(exported.get("edit_token_hash").is_none() && exported.get("search_text").is_none());

    // filters apply
    let (_, body) = app.json(Method::GET, "/api/export.json?place=Hamburg", None, &[]).await;
    assert_eq!(body["count"], 1);
    assert_eq!(body["filter"]["place"], "Hamburg");

    // CSV: BOM, semicolons, one row per story, formula guard, readable legs
    let response = app.call(Method::GET, "/api/export.csv", None, &[]).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()[header::CONTENT_TYPE], "text/csv; charset=utf-8");
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    assert!(bytes.starts_with("\u{feff}id;kind;".as_bytes()));
    let mut reader = csv::ReaderBuilder::new().delimiter(b';').from_reader(&bytes[3..]);
    let headers = reader.headers().unwrap().clone();
    let rows: Vec<csv::StringRecord> = reader.records().map(Result::unwrap).collect();
    assert_eq!(rows.len(), 2);
    let col = |row: &csv::StringRecord, name: &str| row[headers.iter().position(|h| h == name).unwrap()].to_owned();
    let row = rows.iter().find(|r| col(r, "id") == id).unwrap();
    assert!(col(row, "comment").starts_with("'=HYPERLINK"));
    assert!(col(row, "comment").ends_with("Zweite Zeile; mit Semikolon"));
    assert_eq!(col(row, "reasons"), "delay|missed_connection");
    assert_eq!(col(row, "cost_amount_cents"), "1250");
    assert_eq!(col(row, "planned_start"), "07:40");
    assert_eq!(col(row, "planned_legs"), "regional RE 5: Köln Hbf 07:58 → Bonn Hbf 08:20 [cancelled]");

    let (status, _) = app.json(Method::GET, "/api/export.csv?from=2026-02-30", None, &[]).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn imported_stops_are_suggested() {
    let app = setup().await;
    let (_, before) = app.json(Method::GET, "/api/places?q=neumarkt", None, &[]).await;
    assert_eq!(before, json!([]));
    let names = bahnstory::stops::read_stop_names("stop_id,stop_name,location_type\n1,\"Köln, Neumarkt\",1\n".as_bytes()).unwrap();
    bahnstory::stops::import(&app.pool(), &names).await.unwrap();
    let (_, after) = app.json(Method::GET, "/api/places?q=neumarkt", None, &[]).await;
    assert_eq!(after, json!(["Köln, Neumarkt"]));
    // cities (prefix) come before stops
    let (_, koeln) = app.json(Method::GET, "/api/places?q=k%C3%B6ln", None, &[]).await;
    assert_eq!(koeln[0], "Köln");
    // a new import replaces the old stop set
    bahnstory::stops::import(&app.pool(), &Default::default()).await.unwrap();
    let (_, gone) = app.json(Method::GET, "/api/places?q=neumarkt", None, &[]).await;
    assert_eq!(gone, json!([]));
}

#[tokio::test]
async fn flags_hide_after_threshold_and_admin_moderates() {
    let app = setup_with(|c| c.admin_token = Some("a".repeat(40))).await;
    let (id, token) = app.create(problem(), "198.51.100.4").await;
    let uri = format!("/api/stories/{id}/flag");

    assert_eq!(app.flag(&id, "boring", "203.0.113.1").await, StatusCode::UNPROCESSABLE_ENTITY);
    // flags need proof of work
    let (status, _) = app.json(Method::POST, &uri, Some(json!({ "reason": "spam" })), &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // same reporter twice counts once; IPv6 reporters are grouped by /48
    assert_eq!(app.flag(&id, "offensive", "203.0.113.1").await, StatusCode::ACCEPTED);
    assert_eq!(app.flag(&id, "offensive", "203.0.113.1").await, StatusCode::ACCEPTED);
    let (status, _) = app.json(Method::GET, &format!("/api/stories/{id}"), None, &[]).await;
    assert_eq!(status, StatusCode::OK);

    // second distinct reporter reaches the threshold (2)
    assert_eq!(app.flag(&id, "offensive", "203.0.113.2").await, StatusCode::ACCEPTED);
    let (status, _) = app.json(Method::GET, &format!("/api/stories/{id}"), None, &[]).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (_, list) = app.json(Method::GET, "/api/stories", None, &[]).await;
    assert_eq!(list["items"].as_array().unwrap().len(), 0);

    // admin auth
    let (status, _) = app.json(Method::GET, "/api/admin/stories", None, &[]).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let auth = format!("Bearer {}", "a".repeat(40));
    let (status, items) = app.json(Method::GET, "/api/admin/stories?filter=hidden", None, &[("authorization", &auth)]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(items[0]["flag_count"], 2);
    assert_eq!(items[0]["flags"][0]["note"], "Beleidigung");
    assert!(items[0]["flags"][0].get("reporter").is_none());

    let (status, _) = app.json(Method::POST, &format!("/api/admin/stories/{id}/unhide"), None, &[("authorization", &auth)]).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = app.json(Method::GET, &format!("/api/stories/{id}"), None, &[]).await;
    assert_eq!(status, StatusCode::OK);

    // reviewed stories are not auto-hidden again by new flags
    assert_eq!(app.flag(&id, "spam", "198.51.100.10").await, StatusCode::ACCEPTED);
    assert_eq!(app.flag(&id, "spam", "198.51.100.11").await, StatusCode::ACCEPTED);
    let (status, _) = app.json(Method::GET, &format!("/api/stories/{id}"), None, &[]).await;
    assert_eq!(status, StatusCode::OK);
    let (_, flagged) = app.json(Method::GET, "/api/admin/stories", None, &[("authorization", &auth)]).await;
    assert_eq!(flagged[0]["flag_count"], 2, "still listed for the operator");

    // author cannot edit while hidden, but can delete
    app.json(Method::POST, &format!("/api/admin/stories/{id}/hide"), None, &[("authorization", &auth)]).await;
    let (status, _) = app
        .json(Method::PUT, &format!("/api/stories/{id}"), Some(json!({ "story": problem() })), &[("x-edit-token", &token)])
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = app.json(Method::DELETE, &format!("/api/stories/{id}"), None, &[("x-edit-token", &token)]).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = app.json(Method::DELETE, &format!("/api/admin/stories/{id}"), None, &[("authorization", &auth)]).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn admin_disabled_without_token() {
    let app = setup().await;
    let (status, _) =
        app.json(Method::GET, "/api/admin/stories", None, &[("authorization", "Bearer whatever-whatever-whatever-whatever")]).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn place_suggestions() {
    let app = setup().await;
    let (_, places) = app.json(Method::GET, "/api/places?q=koel", None, &[]).await;
    assert_eq!(places[0], "Köln");
    assert!(places.as_array().unwrap().contains(&json!("Köln Hbf")));

    // user-entered places appear only after two uses
    let mut story = positive();
    story["origin"] = json!("Kleinkleckersdorf Süd");
    app.create(story.clone(), "198.51.100.5").await;
    let (_, places) = app.json(Method::GET, "/api/places?q=kleinkleck", None, &[]).await;
    assert_eq!(places, json!([]));
    let (id, token) = app.create(story, "198.51.100.5").await;
    let (_, places) = app.json(Method::GET, "/api/places?q=kleinkleck", None, &[]).await;
    assert_eq!(places, json!(["Kleinkleckersdorf Süd"]));
    app.json(Method::DELETE, &format!("/api/stories/{id}"), None, &[("x-edit-token", &token)]).await;
    let (_, places) = app.json(Method::GET, "/api/places?q=kleinkleck", None, &[]).await;
    assert_eq!(places, json!([]));

    // one story with origin == destination must not reach the threshold alone
    let mut same = positive();
    same["origin"] = json!("Max Mustermann wohnt Hauptstr 1");
    same["destination"] = json!("Max Mustermann wohnt Hauptstr 1");
    app.create(same, "198.51.100.5").await;
    let (_, places) = app.json(Method::GET, "/api/places?q=mustermann", None, &[]).await;
    assert_eq!(places, json!([]));
}

#[tokio::test]
async fn hidden_stories_release_place_suggestions() {
    let app = setup_with(|c| c.flag_hide_threshold = 1).await;
    let mut story = positive();
    story["origin"] = json!("Irgendwohausen");
    let (a, _) = app.create(story.clone(), "198.51.100.6").await;
    app.create(story, "198.51.100.6").await;
    let (_, places) = app.json(Method::GET, "/api/places?q=irgendwo", None, &[]).await;
    assert_eq!(places, json!(["Irgendwohausen"]));
    let (_, stats) = app.json(Method::GET, "/api/stats", None, &[]).await;
    assert_eq!(stats["positives"], 2);
    assert_eq!(app.flag(&a, "spam", "203.0.113.50").await, StatusCode::ACCEPTED);
    let (_, places) = app.json(Method::GET, "/api/places?q=irgendwo", None, &[]).await;
    assert_eq!(places, json!([]));
    let (_, stats) = app.json(Method::GET, "/api/stats", None, &[]).await;
    assert_eq!(stats["positives"], 1, "stats cache invalidated on auto-hide");
}

#[tokio::test]
async fn rate_limit_on_create() {
    let app = setup_with(|c| c.rate_limits = default_rate_limits()).await;
    for _ in 0..3 {
        app.create(positive(), "192.0.2.50").await;
    }
    let captcha = app.solved_captcha().await;
    let response = app
        .call(Method::POST, "/api/stories", Some(json!({ "story": positive(), "captcha": captcha })), &[(
            "x-forwarded-for",
            "192.0.2.50",
        )])
        .await;
    assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
    assert!(response.headers().contains_key(header::RETRY_AFTER));
    // another client is unaffected
    app.create(positive(), "192.0.2.51").await;
}

#[tokio::test]
async fn headers_static_files_and_fallbacks() {
    let app = setup().await;
    let response = app.call(Method::GET, "/api/health", None, &[]).await;
    assert_eq!(response.status(), StatusCode::OK);
    let h = response.headers();
    assert!(h[header::CONTENT_SECURITY_POLICY].to_str().unwrap().contains("frame-ancestors 'none'"));
    assert_eq!(h[header::X_CONTENT_TYPE_OPTIONS], "nosniff");
    assert_eq!(h[header::CACHE_CONTROL], "no-store");
    assert!(!h.contains_key(header::SET_COOKIE));

    let (status, err) = app.json(Method::GET, "/api/does-not-exist", None, &[]).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(err["error"], "not_found");

    // SPA fallback for page routes, no-cache
    let response = app.call(Method::GET, "/story/abc", None, &[]).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()[header::CACHE_CONTROL], "no-cache");

    // hashed assets are immutable, missing files are 404 (not index.html)
    let response = app.call(Method::GET, "/assets/app-123.js", None, &[]).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert!(response.headers()[header::CACHE_CONTROL].to_str().unwrap().contains("immutable"));
    for missing in ["/assets/nope.js", "/assets/nope", "/robots.txt"] {
        let response = app.call(Method::GET, missing, None, &[]).await;
        assert_eq!(response.status(), StatusCode::NOT_FOUND, "{missing}");
    }

    let (_, config) = app.json(Method::GET, "/api/config", None, &[]).await;
    assert_eq!(config["operator"]["name"], "Test");
    assert!(config.get("flag_hide_threshold").is_none());
}
