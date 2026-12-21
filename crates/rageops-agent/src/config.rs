use anyhow::Result;
use rageops_core::Platform;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AgentConfig {
    pub agent_id: String,
    pub platform: Platform,
    pub systemd_service: String,
    pub server_symlink: PathBuf,
    pub artifacts_dir: PathBuf,
    pub server_data_dir: PathBuf,
    pub socket_path: PathBuf,
    pub socket_mode: u32,
    pub http_bind: Option<String>,
    pub rcon_addr: String,
    pub fx_http_url: String,
    pub pre_stop_rcon_command: Option<String>,
    pub pre_stop_delay_secs: u64,
    pub healthcheck_timeout_secs: u64,
    pub radar_url: Option<String>,
    pub radar_token: Option<String>,
    pub telemetry_opt_in: bool,
    pub telemetry_interval_secs: u64,
}

impl Default for AgentConfig {
    fn default() -> Self {
        Self {
            agent_id: "cfx-node-1".to_string(),
            platform: Platform::FivemEnhanced,
            systemd_service: "fivem".to_string(),
            server_symlink: PathBuf::from("/home/fivem/FXServer/server"),
            artifacts_dir: PathBuf::from("/home/fivem/artifacts_new"),
            server_data_dir: PathBuf::from("/home/fivem/FXServer/server-data"),
            socket_path: PathBuf::from("/run/rageops-agent.sock"),
            socket_mode: 0o660,
            http_bind: None,
            rcon_addr: "127.0.0.1:30120".to_string(),
            fx_http_url: "http://127.0.0.1:30120".to_string(),
            pre_stop_rcon_command: None,
            pre_stop_delay_secs: 2,
            healthcheck_timeout_secs: 30,
            radar_url: Some("https://radar.soydex.dev".to_string()),
            radar_token: None,
            telemetry_opt_in: false,
            telemetry_interval_secs: 60,
        }
    }
}

impl AgentConfig {
    pub fn load(path: &Path) -> Result<Self> {
        let raw = std::fs::read_to_string(path)?;
        Ok(toml::from_str(&raw)?)
    }

    pub fn to_toml_string(&self) -> Result<String> {
        Ok(toml::to_string_pretty(self)?)
    }

    pub fn read_rcon_password(&self) -> Option<String> {
        let cfg_path = self.server_data_dir.join("server.cfg");
        let raw = std::fs::read_to_string(cfg_path).ok()?;
        extract_rcon_password(&raw)
    }
}

pub fn extract_rcon_password(server_cfg: &str) -> Option<String> {
    for line in server_cfg.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        if parts.next() == Some("rcon_password")
            && let Some(val) = parts.next()
        {
            let clean = val.trim_matches('"').trim_matches('\'');
            if !clean.is_empty() {
                return Some(clean.to_string());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rcon_password_from_server_cfg() {
        let cfg = "sv_maxclients 32\n# rcon_password ignored\nrcon_password \"s3cr3t!\"\n";
        assert_eq!(extract_rcon_password(cfg).as_deref(), Some("s3cr3t!"));
    }

    #[test]
    fn roundtrips_default_config_toml() {
        let cfg = AgentConfig::default();
        let serialized = cfg.to_toml_string().unwrap();
        let parsed: AgentConfig = toml::from_str(&serialized).unwrap();
        assert_eq!(parsed.platform, Platform::FivemEnhanced);
        assert_eq!(parsed.systemd_service, "fivem");
        assert_eq!(parsed.telemetry_interval_secs, 60);
    }
}
