use crate::artifacts;
use crate::config::AgentConfig;
use crate::lifecycle::{ServiceInfo, query_service};
use chrono::Utc;
use rageops_core::AgentTelemetryReport;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Clone, Serialize)]
pub struct NodeStatus {
    pub agent_id: String,
    pub platform: rageops_core::Platform,
    pub active: String,
    pub online: bool,
    pub pid: Option<u32>,
    pub uptime_secs: u64,
    pub restarts: u32,
    pub build: Option<String>,
    pub players_online: u32,
    pub max_players: Option<u32>,
    pub hostname: Option<String>,
    pub memory_mb: Option<u64>,
    pub cpu_percent: Option<f32>,
    pub latest_radar_build: Option<String>,
    pub update_available: bool,
}

#[derive(Debug, Deserialize)]
struct DynamicInfo {
    clients: Option<u32>,
    #[serde(rename = "sv_maxclients")]
    sv_maxclients: Option<String>,
    hostname: Option<String>,
}

pub async fn collect_status(
    cfg: &AgentConfig,
    client: &Client,
    latest_radar_build: Option<String>,
) -> NodeStatus {
    let svc: ServiceInfo = query_service(&cfg.systemd_service).await;
    let build = artifacts::current_build(&cfg.server_symlink);
    let dyn_info = fetch_dynamic(cfg, client).await;
    let memory_mb = svc.main_pid.and_then(read_proc_rss_mb);

    let players_online = dyn_info.as_ref().and_then(|d| d.clients).unwrap_or(0);
    let max_players = dyn_info
        .as_ref()
        .and_then(|d| d.sv_maxclients.as_deref())
        .and_then(|s| s.parse::<u32>().ok());
    let hostname = dyn_info.and_then(|d| d.hostname);

    let update_available = match (&build, &latest_radar_build) {
        (Some(cur), Some(latest)) => cur != latest,
        _ => false,
    };

    NodeStatus {
        agent_id: cfg.agent_id.clone(),
        platform: cfg.platform,
        active: svc.active,
        online: svc.online,
        pid: svc.main_pid,
        uptime_secs: svc.uptime_secs,
        restarts: svc.n_restarts,
        build,
        players_online,
        max_players,
        hostname,
        memory_mb,
        cpu_percent: None,
        latest_radar_build,
        update_available,
    }
}

pub fn status_to_telemetry(status: &NodeStatus) -> Option<AgentTelemetryReport> {
    let server_build = status.build.clone()?;
    Some(AgentTelemetryReport {
        agent_id: status.agent_id.clone(),
        platform: status.platform,
        server_build,
        players_online: status.players_online,
        tick_rate_hz: None,
        tick_p95_ms: None,
        cpu_percent: status.cpu_percent,
        memory_mb: status.memory_mb,
        uptime_secs: status.uptime_secs,
        crashes_24h: status.restarts,
        reported_at: Utc::now(),
    })
}

async fn fetch_dynamic(cfg: &AgentConfig, client: &Client) -> Option<DynamicInfo> {
    let url = format!("{}/dynamic.json", cfg.fx_http_url.trim_end_matches('/'));
    let resp = client
        .get(&url)
        .timeout(Duration::from_secs(2))
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    resp.json::<DynamicInfo>().await.ok()
}

pub fn read_proc_rss_mb(pid: u32) -> Option<u64> {
    let status = std::fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
    parse_vm_rss_mb(&status)
}

pub fn parse_vm_rss_mb(proc_status: &str) -> Option<u64> {
    for line in proc_status.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            let kb = rest.split_whitespace().next()?.parse::<u64>().ok()?;
            return Some(kb / 1024);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_linux_proc_vm_rss_in_mb() {
        let sample = "Name:\tcfx-server\nVmPeak:\t2048000 kB\nVmRSS:\t942080 kB\nThreads:\t28\n";
        assert_eq!(parse_vm_rss_mb(sample), Some(920));
    }
}
