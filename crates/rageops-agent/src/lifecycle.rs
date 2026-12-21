use crate::config::AgentConfig;
use crate::rcon;
use anyhow::{Result, bail};
use serde::Serialize;
use std::collections::HashMap;
use std::process::Stdio;
use std::time::Duration;
use tokio::process::Command;
use tokio::time::timeout;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlAction {
    Start,
    Stop,
    Restart,
}

impl ControlAction {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "start" => Some(Self::Start),
            "stop" => Some(Self::Stop),
            "restart" => Some(Self::Restart),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Stop => "stop",
            Self::Restart => "restart",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ServiceInfo {
    pub active: String,
    pub online: bool,
    pub main_pid: Option<u32>,
    pub n_restarts: u32,
    pub uptime_secs: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ControlOutcome {
    pub ok: bool,
    pub action: String,
    pub kicked: bool,
    pub stderr: String,
}

pub async fn query_service(service: &str) -> ServiceInfo {
    let props = run_command(
        "systemctl",
        &[
            "show",
            service,
            "--property=ActiveState,MainPID,NRestarts,ActiveEnterTimestampMonotonic",
        ],
        Duration::from_secs(5),
    )
    .await;

    let Ok(output) = props else {
        return ServiceInfo {
            active: "unknown".to_string(),
            online: false,
            main_pid: None,
            n_restarts: 0,
            uptime_secs: 0,
        };
    };

    let map = parse_systemd_properties(&output.stdout);
    let active = map
        .get("ActiveState")
        .cloned()
        .unwrap_or_else(|| "unknown".to_string());
    let online = active == "active";
    let main_pid = map
        .get("MainPID")
        .and_then(|v| v.parse::<u32>().ok())
        .filter(|&pid| pid > 0);
    let n_restarts = map
        .get("NRestarts")
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(0);
    let uptime_secs = if online {
        compute_uptime_from_monotonic(
            map.get("ActiveEnterTimestampMonotonic")
                .and_then(|v| v.parse::<u64>().ok()),
        )
    } else {
        0
    };

    ServiceInfo {
        active,
        online,
        main_pid,
        n_restarts,
        uptime_secs,
    }
}

pub async fn execute_control(cfg: &AgentConfig, action: ControlAction) -> ControlOutcome {
    let mut kicked = false;
    if matches!(action, ControlAction::Stop | ControlAction::Restart) {
        let current = query_service(&cfg.systemd_service).await;
        if current.online
            && let Some(template) = &cfg.pre_stop_rcon_command
            && let Some(pass) = cfg.read_rcon_password()
        {
            let cmd = template.replace("{action}", action.as_str());
            if rcon::send_rcon(&cfg.rcon_addr, &pass, &cmd, Duration::from_secs(2))
                .await
                .is_ok()
            {
                kicked = true;
                if cfg.pre_stop_delay_secs > 0 {
                    tokio::time::sleep(Duration::from_secs(cfg.pre_stop_delay_secs)).await;
                }
            }
        }
    }

    match run_command(
        "systemctl",
        &[action.as_str(), &cfg.systemd_service],
        Duration::from_secs(20),
    )
    .await
    {
        Ok(res) => ControlOutcome {
            ok: res.ok,
            action: action.as_str().to_string(),
            kicked,
            stderr: res.stderr,
        },
        Err(err) => ControlOutcome {
            ok: false,
            action: action.as_str().to_string(),
            kicked,
            stderr: format!("{err:#}"),
        },
    }
}

pub async fn read_logs(service: &str, lines: usize) -> Result<String> {
    let clamped = lines.clamp(10, 500).to_string();
    let res = run_command(
        "journalctl",
        &[
            "-u",
            service,
            "-n",
            &clamped,
            "--no-pager",
            "--output=short-iso",
        ],
        Duration::from_secs(15),
    )
    .await?;

    if res.ok {
        Ok(res.stdout)
    } else {
        bail!(
            "{}",
            if res.stderr.is_empty() {
                res.stdout
            } else {
                res.stderr
            }
        )
    }
}

pub fn spawn_log_stream(service: &str, initial_lines: usize) -> Result<tokio::process::Child> {
    let clamped = initial_lines.clamp(0, 200).to_string();
    let child = Command::new("journalctl")
        .args([
            "-u",
            service,
            "-n",
            &clamped,
            "-f",
            "--no-pager",
            "--output=short-iso",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()?;
    Ok(child)
}

struct CmdResult {
    ok: bool,
    stdout: String,
    stderr: String,
}

async fn run_command(bin: &str, args: &[&str], limit: Duration) -> Result<CmdResult> {
    let fut = Command::new(bin).args(args).output();
    let output = timeout(limit, fut).await??;
    Ok(CmdResult {
        ok: output.status.success(),
        stdout: String::from_utf8_lossy(&output.stdout).trim().to_string(),
        stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
    })
}

pub fn parse_systemd_properties(raw: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in raw.lines() {
        if let Some((k, v)) = line.split_once('=') {
            map.insert(k.trim().to_string(), v.trim().to_string());
        }
    }
    map
}

fn compute_uptime_from_monotonic(enter_usec: Option<u64>) -> u64 {
    let Some(enter_usec) = enter_usec.filter(|&v| v > 0) else {
        return 0;
    };
    let Ok(proc_uptime) = std::fs::read_to_string("/proc/uptime") else {
        return 0;
    };
    let Some(boot_secs) = proc_uptime
        .split_whitespace()
        .next()
        .and_then(|s| s.parse::<f64>().ok())
    else {
        return 0;
    };
    let enter_secs = (enter_usec as f64) / 1_000_000.0;
    (boot_secs - enter_secs).max(0.0) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_systemd_show_properties() {
        let raw = "ActiveState=active\nMainPID=4210\nNRestarts=2\nActiveEnterTimestampMonotonic=15000000\n";
        let map = parse_systemd_properties(raw);
        assert_eq!(map.get("ActiveState").map(String::as_str), Some("active"));
        assert_eq!(map.get("MainPID").map(String::as_str), Some("4210"));
        assert_eq!(map.get("NRestarts").map(String::as_str), Some("2"));
    }

    #[test]
    fn parses_control_actions_strictly() {
        assert_eq!(ControlAction::parse("start"), Some(ControlAction::Start));
        assert_eq!(
            ControlAction::parse("RESTART"),
            Some(ControlAction::Restart)
        );
        assert_eq!(ControlAction::parse("reload"), None);
    }
}
