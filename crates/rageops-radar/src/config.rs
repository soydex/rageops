use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct RadarConfig {
    pub bind_addr: SocketAddr,
    pub db_path: PathBuf,
    pub log_json: bool,
    pub artifacts_interval: Duration,
    pub natives_interval: Duration,
    pub announcements_interval: Duration,
    pub ecosystem_interval: Duration,
    pub github_token: Option<String>,
    pub discord_webhook_url: Option<String>,
    pub agent_token: Option<String>,
    pub cors_origins: Vec<String>,
    pub public_url: String,
    pub run_collectors: bool,
}

impl RadarConfig {
    pub fn from_env() -> anyhow::Result<Self> {
        let bind_addr: SocketAddr = std::env::var("RAGEOPS_BIND")
            .unwrap_or_else(|_| "127.0.0.1:8080".to_string())
            .parse()?;

        let db_path = PathBuf::from(
            std::env::var("RAGEOPS_DB_PATH").unwrap_or_else(|_| "./data/rageops.db".to_string()),
        );

        let log_json = std::env::var("RAGEOPS_LOG_FORMAT")
            .map(|v| v.eq_ignore_ascii_case("compact") || v.eq_ignore_ascii_case("json"))
            .unwrap_or(false);

        let artifacts_interval =
            Duration::from_secs(env_u64("RAGEOPS_ARTIFACTS_INTERVAL_SECS", 300));
        let natives_interval = Duration::from_secs(env_u64("RAGEOPS_NATIVES_INTERVAL_SECS", 3600));
        let announcements_interval =
            Duration::from_secs(env_u64("RAGEOPS_ANNOUNCEMENTS_INTERVAL_SECS", 600));
        let ecosystem_interval =
            Duration::from_secs(env_u64("RAGEOPS_ECOSYSTEM_INTERVAL_SECS", 900));

        let github_token = non_empty_env("RAGEOPS_GITHUB_TOKEN");
        let discord_webhook_url = non_empty_env("RAGEOPS_DISCORD_WEBHOOK_URL");
        let agent_token = non_empty_env("RAGEOPS_AGENT_TOKEN");

        let cors_origins = std::env::var("RAGEOPS_CORS_ORIGINS")
            .unwrap_or_else(|_| "*".to_string())
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        let public_url = std::env::var("RAGEOPS_PUBLIC_URL")
            .unwrap_or_else(|_| "https://radar.soydex.dev".to_string());

        let run_collectors = std::env::var("RAGEOPS_DISABLE_COLLECTORS")
            .map(|v| v != "1" && !v.eq_ignore_ascii_case("true"))
            .unwrap_or(true);

        Ok(Self {
            bind_addr,
            db_path,
            log_json,
            artifacts_interval,
            natives_interval,
            announcements_interval,
            ecosystem_interval,
            github_token,
            discord_webhook_url,
            agent_token,
            cors_origins,
            public_url,
            run_collectors,
        })
    }
}

fn env_u64(key: &str, default: u64) -> u64 {
    std::env::var(key)
        .ok()
        .and_then(|v| v.trim().parse::<u64>().ok())
        .filter(|&v| v > 0)
        .unwrap_or(default)
}

fn non_empty_env(key: &str) -> Option<String> {
    std::env::var(key)
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}
