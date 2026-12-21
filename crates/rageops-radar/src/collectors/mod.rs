pub mod announcements;
pub mod artifacts;
pub mod ecosystem;
pub mod natives;

use crate::config::RadarConfig;
use crate::db::Database;
use crate::webhook::DiscordNotifier;
use anyhow::Result;
use rageops_core::RadarEvent;
use reqwest::Client;
use std::time::Duration;
use tokio::sync::broadcast;
use tokio::task::JoinHandle;
use tracing::{error, info};

#[derive(Clone)]
pub struct CollectorContext {
    pub db: Database,
    pub client: Client,
    pub notifier: DiscordNotifier,
    pub events: broadcast::Sender<RadarEvent>,
    pub github_token: Option<String>,
}

pub fn build_http_client() -> Result<Client> {
    let client = Client::builder()
        .user_agent("rageops-radar/0.1 (+https://github.com/soydex/rageops)")
        .timeout(Duration::from_secs(45))
        .connect_timeout(Duration::from_secs(10))
        .build()?;
    Ok(client)
}

pub fn spawn_all(ctx: CollectorContext, cfg: &RadarConfig) -> Vec<JoinHandle<()>> {
    vec![
        spawn_loop(
            "artifacts",
            cfg.artifacts_interval,
            ctx.clone(),
            |c| async move { artifacts::collect(&c).await },
        ),
        spawn_loop(
            "announcements",
            cfg.announcements_interval,
            ctx.clone(),
            |c| async move { announcements::collect(&c).await },
        ),
        spawn_loop(
            "natives",
            cfg.natives_interval,
            ctx.clone(),
            |c| async move { natives::collect(&c).await },
        ),
        spawn_loop("ecosystem", cfg.ecosystem_interval, ctx, |c| async move {
            ecosystem::collect(&c).await
        }),
    ]
}

pub async fn run_once(ctx: &CollectorContext, target: Option<&str>) -> Result<()> {
    let all = target.is_none() || target == Some("all");
    if all || target == Some("artifacts") {
        run_tracked("artifacts", ctx, artifacts::collect(ctx).await);
    }
    if all || target == Some("announcements") {
        run_tracked("announcements", ctx, announcements::collect(ctx).await);
    }
    if all || target == Some("natives") {
        run_tracked("natives", ctx, natives::collect(ctx).await);
    }
    if all || target == Some("ecosystem") {
        run_tracked("ecosystem", ctx, ecosystem::collect(ctx).await);
    }
    Ok(())
}

fn spawn_loop<F, Fut>(
    name: &'static str,
    interval: Duration,
    ctx: CollectorContext,
    task: F,
) -> JoinHandle<()>
where
    F: Fn(CollectorContext) -> Fut + Send + Sync + 'static,
    Fut: std::future::Future<Output = Result<u64>> + Send,
{
    tokio::spawn(async move {
        let mut ticker = tokio::time::interval(interval);
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            ticker.tick().await;
            let result = task(ctx.clone()).await;
            run_tracked(name, &ctx, result);
        }
    })
}

fn run_tracked(name: &str, ctx: &CollectorContext, result: Result<u64>) {
    match result {
        Ok(count) => {
            info!(collector = name, items = count, "collector run completed");
            if let Err(err) = ctx.db.record_collector_run(name, true, count, None) {
                error!(collector = name, error = %err, "failed to record collector run");
            }
        }
        Err(err) => {
            let msg = format!("{err:#}");
            error!(collector = name, error = %msg, "collector run failed");
            if let Err(db_err) = ctx.db.record_collector_run(name, false, 0, Some(&msg)) {
                error!(collector = name, error = %db_err, "failed to record collector error");
            }
        }
    }
}
