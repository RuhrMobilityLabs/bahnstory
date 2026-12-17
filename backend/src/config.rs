//! Configuration from environment variables. See docs/configuration.md.

use std::{net::SocketAddr, path::PathBuf, time::Duration};

use anyhow::{Context, bail};
use serde::Serialize;

use crate::ratelimit::{Action, Rule};

/// Operator details shown on the imprint and privacy pages.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Operator {
    pub name: String,
    pub address: String,
    pub email: String,
    pub phone: String,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub bind: SocketAddr,
    pub database_path: PathBuf,
    pub static_dir: PathBuf,
    /// Use the last `X-Forwarded-For` entry as client IP. Only enable behind a proxy
    /// that is the only way to reach the app (Traefik in the Compose setup).
    pub trust_proxy: bool,
    pub admin_token: Option<String>,
    /// Optional master secret from the environment (keeps it out of database backups).
    pub secret: Option<String>,
    pub captcha_max_number: u64,
    pub captcha_ttl: Duration,
    /// Hide a story automatically after this many distinct flags (0 = never).
    pub flag_hide_threshold: i64,
    pub operator: Operator,
    pub rate_limits: Vec<(Action, Rule)>,
    /// Factor applied to all rate limits; only for automated tests (default 1).
    pub rate_limit_scale: f64,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let bind = env_or("BAHNSTORY_BIND", "0.0.0.0:8080")
            .parse()
            .context("BAHNSTORY_BIND must be host:port")?;
        let admin_token = std::env::var("BAHNSTORY_ADMIN_TOKEN")
            .ok()
            .map(|t| t.trim().to_owned())
            .filter(|t| !t.is_empty());
        if let Some(token) = &admin_token
            && token.len() < 32
        {
            bail!("BAHNSTORY_ADMIN_TOKEN must be at least 32 characters (or unset to disable the admin API)");
        }
        let secret = std::env::var("BAHNSTORY_SECRET").ok().map(|t| t.trim().to_owned()).filter(|t| !t.is_empty());
        if let Some(secret) = &secret
            && secret.len() < 32
        {
            bail!("BAHNSTORY_SECRET must be at least 32 characters (or unset to use a generated secret)");
        }
        let rate_limit_scale: f64 = env_or("BAHNSTORY_RATE_LIMIT_SCALE", "1")
            .parse()
            .context("BAHNSTORY_RATE_LIMIT_SCALE must be a number")?;
        if !(1.0..=1000.0).contains(&rate_limit_scale) {
            bail!("BAHNSTORY_RATE_LIMIT_SCALE must be between 1 and 1000");
        }
        let captcha_max_number: u64 = env_or("BAHNSTORY_CAPTCHA_MAX_NUMBER", "150000")
            .parse()
            .context("BAHNSTORY_CAPTCHA_MAX_NUMBER must be a number")?;
        if !(1_000..=10_000_000).contains(&captcha_max_number) {
            bail!("BAHNSTORY_CAPTCHA_MAX_NUMBER must be between 1000 and 10000000");
        }
        Ok(Self {
            bind,
            database_path: env_or("BAHNSTORY_DATABASE", "./data/bahnstory.db").into(),
            static_dir: env_or("BAHNSTORY_STATIC_DIR", "../frontend/dist").into(),
            trust_proxy: matches!(
                env_or("BAHNSTORY_TRUST_PROXY", "false").to_ascii_lowercase().as_str(),
                "1" | "true" | "yes"
            ),
            admin_token,
            secret,
            captcha_max_number,
            captcha_ttl: Duration::from_secs(600),
            flag_hide_threshold: env_or("BAHNSTORY_FLAG_HIDE_THRESHOLD", "5")
                .parse()
                .context("BAHNSTORY_FLAG_HIDE_THRESHOLD must be a number")?,
            operator: Operator {
                name: env_or("BAHNSTORY_OPERATOR_NAME", ""),
                address: env_or("BAHNSTORY_OPERATOR_ADDRESS", "").replace("\\n", "\n"),
                email: env_or("BAHNSTORY_OPERATOR_EMAIL", ""),
                phone: env_or("BAHNSTORY_OPERATOR_PHONE", ""),
            },
            rate_limits: default_rate_limits().into_iter().map(|(a, r)| (a, r.scaled(rate_limit_scale))).collect(),
            rate_limit_scale,
        })
    }
}

/// Default per-IP limits, see docs/plan/06-security-and-privacy.md.
pub fn default_rate_limits() -> Vec<(Action, Rule)> {
    vec![
        (Action::Create, Rule::per_window(6, 3, Duration::from_secs(600))),
        (Action::Modify, Rule::per_window(30, 10, Duration::from_secs(600))),
        (Action::Flag, Rule::per_window(10, 5, Duration::from_secs(600))),
        (Action::Challenge, Rule::per_window(60, 20, Duration::from_secs(600))),
        (Action::Admin, Rule::per_window(30, 10, Duration::from_secs(600))),
        (Action::Search, Rule::per_window(120, 30, Duration::from_secs(60))),
        (Action::Report, Rule::per_window(10, 3, Duration::from_secs(600))),
        (Action::Export, Rule::per_window(20, 5, Duration::from_secs(600))),
    ]
}

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_owned())
}
