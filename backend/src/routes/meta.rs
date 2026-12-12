use axum::{Json, extract::State};
use serde::Serialize;
use serde_json::{Value, json};

use super::rate_limit;
use crate::{AppState, captcha, client_ip::ClientIp, config::Operator, error::ApiResult, now_unix, ratelimit::Action};

pub async fn health(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    sqlx::query("SELECT 1").execute(&state.pool).await?;
    Ok(Json(json!({ "status": "ok" })))
}

#[derive(Serialize)]
pub struct PublicConfig {
    operator: Operator,
}

pub async fn config(State(state): State<AppState>) -> Json<PublicConfig> {
    Json(PublicConfig { operator: state.config.operator.clone() })
}

pub async fn challenge(State(state): State<AppState>, ClientIp(ip): ClientIp) -> ApiResult<Json<captcha::Challenge>> {
    rate_limit(&state, Action::Challenge, ip)?;
    Ok(Json(captcha::issue(
        &state.keys.captcha,
        state.config.captcha_max_number,
        now_unix(),
        state.config.captcha_ttl.as_secs() as i64,
    )))
}
