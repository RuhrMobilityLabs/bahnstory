use std::{io::IsTerminal, net::SocketAddr};

use anyhow::Context;
use bahnstory::{AppState, app, config::Config, db, spawn_housekeeping};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // `bahnstory healthcheck` – used by the container HEALTHCHECK (no curl in distroless).
    if std::env::args().nth(1).as_deref() == Some("healthcheck") {
        return healthcheck().await;
    }
    // `bahnstory import-stops <stops.txt>` – import a GTFS stop list as place suggestions.
    if std::env::args().nth(1).as_deref() == Some("import-stops") {
        return import_stops().await;
    }

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_env("BAHNSTORY_LOG").unwrap_or_else(|_| EnvFilter::new("info")))
        .with_ansi(std::io::stdout().is_terminal())
        .init();

    let config = Config::from_env()?;
    if !config.static_dir.join("index.html").exists() {
        tracing::warn!(dir = %config.static_dir.display(), "frontend build not found; only the API is served");
    }
    if config.operator.name.is_empty() || config.operator.email.is_empty() {
        tracing::warn!("BAHNSTORY_OPERATOR_NAME/EMAIL not set: imprint and privacy pages are incomplete");
    }
    if config.rate_limit_scale != 1.0 {
        tracing::warn!(scale = config.rate_limit_scale, "rate limits are scaled – only use this for automated tests");
    }
    let pool = db::connect(&config.database_path).await?;
    let bind = config.bind;
    let state = AppState::new(config, pool.clone()).await?;
    spawn_housekeeping(state.clone());

    let listener = TcpListener::bind(bind).await.with_context(|| format!("binding {bind}"))?;
    tracing::info!(%bind, "bahnstory listening");
    axum::serve(listener, app(state).into_make_service_with_connect_info::<SocketAddr>())
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    pool.close().await;
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut signal) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            signal.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! { _ = ctrl_c => {}, _ = terminate => {} }
    tracing::info!("shutting down");
}

async fn import_stops() -> anyhow::Result<()> {
    let path = std::env::args().nth(2).context("usage: bahnstory import-stops <stops.txt>")?;
    let file = std::fs::File::open(&path).with_context(|| format!("opening {path}"))?;
    let names = bahnstory::stops::read_stop_names(std::io::BufReader::new(file))?;
    let config = Config::from_env()?;
    let pool = db::connect(&config.database_path).await?;
    let count = bahnstory::stops::import(&pool, &names).await?;
    pool.close().await;
    println!("imported {count} stop names from {path}");
    Ok(())
}

async fn healthcheck() -> anyhow::Result<()> {
    let bind: SocketAddr = std::env::var("BAHNSTORY_BIND").unwrap_or_else(|_| "0.0.0.0:8080".into()).parse()?;
    let addr = SocketAddr::from(([127, 0, 0, 1], bind.port()));
    let mut stream = tokio::time::timeout(std::time::Duration::from_secs(3), TcpStream::connect(addr)).await??;
    stream.write_all(b"GET /api/health HTTP/1.0\r\nHost: localhost\r\n\r\n").await?;
    let mut response = Vec::new();
    tokio::time::timeout(std::time::Duration::from_secs(3), stream.read_to_end(&mut response)).await??;
    if response.starts_with(b"HTTP/1.0 200") || response.starts_with(b"HTTP/1.1 200") {
        Ok(())
    } else {
        anyhow::bail!("unhealthy")
    }
}
