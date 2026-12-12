//! SQLite connection pool, migrations, server secret and built-in place list.

use std::{path::Path, str::FromStr, time::Duration};

use anyhow::Context;
use rand::Rng;
use sqlx::{
    SqlitePool,
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous},
};

use crate::{places_data::BUILTIN_PLACES, text};

pub async fn connect(path: &Path) -> anyhow::Result<SqlitePool> {
    if let Some(dir) = path.parent()
        && !dir.as_os_str().is_empty()
    {
        std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    }
    let options = SqliteConnectOptions::from_str("sqlite://")?
        .filename(path)
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .synchronous(SqliteSynchronous::Normal)
        .foreign_keys(true)
        .busy_timeout(Duration::from_secs(5));
    let pool = SqlitePoolOptions::new()
        .max_connections(8)
        .connect_with(options)
        .await
        .with_context(|| format!("opening database {}", path.display()))?;
    sqlx::migrate!("./migrations").run(&pool).await.context("running migrations")?;
    seed_places(&pool).await?;
    backfill_keys(&pool).await?;
    Ok(pool)
}

/// Compute the filter keys of stories stored before migration 0003 (V2).
async fn backfill_keys(pool: &SqlitePool) -> anyhow::Result<()> {
    let rows: Vec<(String, String, String, Option<String>)> =
        sqlx::query_as("SELECT id, origin, destination, line FROM stories WHERE origin_key IS NULL")
            .fetch_all(pool)
            .await?;
    if rows.is_empty() {
        return Ok(());
    }
    let mut tx = pool.begin().await?;
    for (id, origin, destination, line) in &rows {
        let keys: Vec<String> = line.as_deref().map(text::line_key).filter(|k| !k.is_empty()).into_iter().collect();
        sqlx::query("UPDATE stories SET origin_key = ?, destination_key = ?, line_keys = ? WHERE id = ?")
            .bind(text::place_key(origin))
            .bind(text::place_key(destination))
            .bind(serde_json::to_string(&keys)?)
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    tracing::info!(stories = rows.len(), "computed filter keys for existing stories");
    Ok(())
}

/// Load the server secret, creating it on first start (used when `BAHNSTORY_SECRET` is not
/// set). Sub-keys for the captcha and for pseudonyms are derived from it, so it must
/// survive restarts.
pub async fn server_secret(pool: &SqlitePool) -> anyhow::Result<Vec<u8>> {
    let mut fresh = [0u8; 32];
    rand::rng().fill_bytes(&mut fresh);
    sqlx::query("INSERT OR IGNORE INTO settings (key, value) VALUES ('secret', ?)")
        .bind(hex::encode(fresh))
        .execute(pool)
        .await?;
    let stored: String = sqlx::query_scalar("SELECT value FROM settings WHERE key = 'secret'").fetch_one(pool).await?;
    hex::decode(stored).context("corrupt server secret")
}

async fn seed_places(pool: &SqlitePool) -> anyhow::Result<()> {
    let mut tx = pool.begin().await?;
    for name in BUILTIN_PLACES {
        sqlx::query(
            "INSERT INTO places (name, folded, builtin) VALUES (?, ?, 1)
             ON CONFLICT (name) DO UPDATE SET builtin = 1",
        )
        .bind(name)
        .bind(text::fold(name))
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(())
}

/// Flag reporter pseudonyms are replaced by random values after this many days, so a
/// database copy cannot be used to recover reporter IPs for old flags.
pub const FLAG_PSEUDONYM_DAYS: i64 = 30;

/// Remove expired replay-protection entries and age out flag pseudonyms.
pub async fn cleanup(pool: &SqlitePool, now: i64, pseudonym_cutoff: &str) -> anyhow::Result<()> {
    sqlx::query("DELETE FROM used_challenges WHERE expires_at < ?").bind(now).execute(pool).await?;
    sqlx::query(
        "UPDATE flags SET reporter = 'expired:' || lower(hex(randomblob(16)))
         WHERE created_at < ? AND reporter NOT LIKE 'expired:%'",
    )
    .bind(pseudonym_cutoff)
    .execute(pool)
    .await?;
    Ok(())
}
