use crate::config::AgentConfig;
use crate::metrics::{collect_status, status_to_telemetry};
use rageops_core::ArtifactRecord;
use reqwest::Client;
use std::sync::{Arc, RwLock};
use std::time::Duration;
use tokio::task::JoinHandle;
use tracing::{debug, warn};

pub fn spawn_radar_sync(
    cfg: AgentConfig,
    client: Client,
    latest_build: Arc<RwLock<Option<String>>>,
) -> Option<JoinHandle<()>> {
    let radar_url = cfg.radar_url.clone()?;
    let interval_secs = cfg.telemetry_interval_secs.max(15);

    Some(tokio::spawn(async move {
        let mut ticker = tokio::time::interval(Duration::from_secs(interval_secs));
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let base = radar_url.trim_end_matches('/');

        loop {
            ticker.tick().await;

            if let Some(latest) = fetch_latest_build(&client, base, cfg.platform.as_str()).await
                && let Ok(mut guard) = latest_build.write()
            {
                *guard = Some(latest);
            }

            if cfg.telemetry_opt_in {
                let current_latest = latest_build.read().ok().and_then(|g| g.clone());
                let status = collect_status(&cfg, &client, current_latest).await;
                if let Some(report) = status_to_telemetry(&status) {
                    let endpoint = format!("{base}/api/v1/agent/telemetry");
                    let mut req = client.post(&endpoint).json(&report);
                    if let Some(token) = &cfg.radar_token {
                        req = req.bearer_auth(token);
                    }
                    match req.timeout(Duration::from_secs(10)).send().await {
                        Ok(resp) if resp.status().is_success() => {
                            debug!(build = %report.server_build, "pushed telemetry to rageops-radar");
                        }
                        Ok(resp) => {
                            warn!(status = %resp.status(), "rageops-radar rejected telemetry");
                        }
                        Err(err) => {
                            warn!(error = %err, "failed to push telemetry to rageops-radar");
                        }
                    }
                }
            }
        }
    }))
}

async fn fetch_latest_build(client: &Client, base: &str, platform: &str) -> Option<String> {
    let url = format!("{base}/api/v1/artifacts?platform={platform}&limit=1");
    let resp = client
        .get(&url)
        .timeout(Duration::from_secs(8))
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let items: Vec<ArtifactRecord> = resp.json().await.ok()?;
    items.into_iter().next().map(|a| a.build)
}
