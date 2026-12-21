mod api;
mod collectors;
mod config;
mod db;
mod feed;
mod webhook;

use crate::api::AppState;
use crate::collectors::CollectorContext;
use crate::config::RadarConfig;
use crate::db::Database;
use crate::webhook::DiscordNotifier;
use anyhow::Result;
use chrono::Utc;
use clap::{Parser, Subcommand};
use rageops_core::{diff_catalogs, parse_natives_json};
use std::path::PathBuf;
use tokio::sync::broadcast;
use tracing::info;
use tracing_subscriber::EnvFilter;

#[derive(Parser)]
#[command(
    name = "rageops-radar",
    version,
    about = "RAGE / Cfx.re / SixM ecosystem radar"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    Serve,
    PollOnce {
        #[arg(long)]
        collector: Option<String>,
    },
    DiffNatives {
        old_file: PathBuf,
        new_file: PathBuf,
        #[arg(long, default_value = "local")]
        source: String,
    },
    InspectStream {
        #[arg(long)]
        filter: Option<String>,
        #[arg(long, default_value_t = 10)]
        limit: usize,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let _ = dotenvy::dotenv();
    let cli = Cli::parse();
    let cfg = RadarConfig::from_env()?;
    init_tracing(cfg.log_json);

    match cli.command.unwrap_or(Command::Serve) {
        Command::Serve => serve(cfg).await,
        Command::PollOnce { collector } => poll_once(cfg, collector).await,
        Command::DiffNatives {
            old_file,
            new_file,
            source,
        } => diff_natives_cli(old_file, new_file, source),
        Command::InspectStream { filter, limit } => inspect_stream_cli(filter, limit).await,
    }
}

async fn serve(cfg: RadarConfig) -> Result<()> {
    let db = Database::open(&cfg.db_path)?;
    let client = collectors::build_http_client()?;
    let notifier = DiscordNotifier::new(client.clone(), cfg.discord_webhook_url.clone());
    let (events, _) = broadcast::channel(256);

    let handles = if cfg.run_collectors {
        let ctx = CollectorContext {
            db: db.clone(),
            client,
            notifier,
            events: events.clone(),
            github_token: cfg.github_token.clone(),
        };
        collectors::spawn_all(ctx, &cfg)
    } else {
        Vec::new()
    };

    let state = AppState {
        db,
        events,
        agent_token: cfg.agent_token.clone(),
        public_url: cfg.public_url.clone(),
        started_at: Utc::now(),
    };
    let app = api::build_router(state, &cfg.cors_origins);

    let listener = tokio::net::TcpListener::bind(cfg.bind_addr).await?;
    info!(bind = %cfg.bind_addr, db = %cfg.db_path.display(), "rageops-radar listening");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    for handle in handles {
        handle.abort();
    }
    Ok(())
}

async fn poll_once(cfg: RadarConfig, collector: Option<String>) -> Result<()> {
    let db = Database::open(&cfg.db_path)?;
    let client = collectors::build_http_client()?;
    let notifier = DiscordNotifier::new(client.clone(), cfg.discord_webhook_url.clone());
    let (events, _) = broadcast::channel(64);
    let ctx = CollectorContext {
        db,
        client,
        notifier,
        events,
        github_token: cfg.github_token.clone(),
    };
    collectors::run_once(&ctx, collector.as_deref()).await
}

fn diff_natives_cli(old_file: PathBuf, new_file: PathBuf, source: String) -> Result<()> {
    let old_raw = std::fs::read_to_string(&old_file)?;
    let new_raw = std::fs::read_to_string(&new_file)?;
    let old_cat = parse_natives_json(&old_raw)?;
    let new_cat = parse_natives_json(&new_raw)?;
    let diffs = diff_catalogs(&source, "cli-diff", &old_cat, &new_cat, Utc::now());
    println!("{}", serde_json::to_string_pretty(&diffs)?);
    Ok(())
}

async fn inspect_stream_cli(filter: Option<String>, limit: usize) -> Result<()> {
    let client = collectors::build_http_client()?;
    let bytes = client
        .get("https://frontend.cfx-services.net/api/servers/streamRedir/")
        .send()
        .await?
        .error_for_status()?
        .bytes()
        .await?;
    let decoded = rageops_core::decode_stream(&bytes);
    let needle = filter.map(|f| f.to_ascii_lowercase());
    let mut shown = 0usize;
    for srv in decoded.servers {
        let matched = match &needle {
            None => true,
            Some(n) => {
                srv.data.server.to_ascii_lowercase().contains(n)
                    || srv.data.hostname.to_ascii_lowercase().contains(n)
                    || srv.data.vars.iter().any(|(k, v)| {
                        k.to_ascii_lowercase().contains(n) || v.to_ascii_lowercase().contains(n)
                    })
            }
        };
        if !matched {
            continue;
        }
        let platform = rageops_core::classify_server(&srv.data.server, &srv.data.vars);
        println!(
            "{}",
            serde_json::to_string(&serde_json::json!({
                "endpoint": srv.endpoint,
                "platform": platform,
                "clients": srv.data.clients,
                "server": srv.data.server,
                "resources_count": srv.data.resources.len(),
                "vars": srv.data.vars,
            }))?
        );
        shown += 1;
        if shown >= limit {
            break;
        }
    }
    Ok(())
}

fn init_tracing(compact: bool) {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,rageops_radar=debug"));
    if compact {
        tracing_subscriber::fmt()
            .with_env_filter(filter)
            .compact()
            .with_ansi(false)
            .init();
    } else {
        tracing_subscriber::fmt().with_env_filter(filter).init();
    }
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sig) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            sig.recv().await;
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
