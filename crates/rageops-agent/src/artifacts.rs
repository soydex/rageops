use crate::config::AgentConfig;
use crate::lifecycle::{ControlAction, execute_control, query_service};
use anyhow::{Context, Result, bail};
use reqwest::Client;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use tokio::process::Command;

const PREVIOUS_MARKER: &str = ".rageops-previous";

#[derive(Debug, Clone, Serialize)]
pub struct InstalledArtifact {
    pub build: String,
    pub path: PathBuf,
    pub active: bool,
    pub previous: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ArtifactsInventory {
    pub symlink: PathBuf,
    pub active_build: Option<String>,
    pub previous_build: Option<String>,
    pub installed: Vec<InstalledArtifact>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SwitchOutcome {
    pub ok: bool,
    pub previous_build: Option<String>,
    pub active_build: Option<String>,
    pub rolled_back: bool,
    pub message: String,
}

pub fn validate_build_name(name: &str) -> Result<()> {
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed.len() > 64 {
        bail!("build name must be 1..64 characters");
    }
    if trimmed == "." || trimmed == ".." || trimmed.contains("..") {
        bail!("invalid build name");
    }
    if !trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
    {
        bail!("build name contains disallowed characters");
    }
    Ok(())
}

pub fn current_build(symlink: &Path) -> Option<String> {
    let target = std::fs::read_link(symlink).ok()?;
    target
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .filter(|s| !s.is_empty())
}

pub fn previous_build(artifacts_dir: &Path) -> Option<String> {
    let raw = std::fs::read_to_string(artifacts_dir.join(PREVIOUS_MARKER)).ok()?;
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

pub fn inventory(cfg: &AgentConfig) -> Result<ArtifactsInventory> {
    let active = current_build(&cfg.server_symlink);
    let prev = previous_build(&cfg.artifacts_dir);
    let mut installed = Vec::new();

    if cfg.artifacts_dir.is_dir() {
        for entry in std::fs::read_dir(&cfg.artifacts_dir)? {
            let entry = entry?;
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            installed.push(InstalledArtifact {
                active: active.as_deref() == Some(name.as_str()),
                previous: prev.as_deref() == Some(name.as_str()),
                build: name,
                path,
            });
        }
    }

    installed.sort_by(|a, b| b.build.cmp(&a.build));

    Ok(ArtifactsInventory {
        symlink: cfg.server_symlink.clone(),
        active_build: active,
        previous_build: prev,
        installed,
    })
}

pub fn atomic_symlink_swap(
    symlink: &Path,
    target: &Path,
    artifacts_dir: &Path,
) -> Result<Option<String>> {
    if !target.is_dir() {
        bail!(
            "target artifact directory does not exist: {}",
            target.display()
        );
    }

    let previous = current_build(symlink);
    let parent = symlink
        .parent()
        .context("server_symlink has no parent directory")?;
    std::fs::create_dir_all(parent)?;

    let temp_link = parent.join(format!(".rageops-link-{}", std::process::id()));
    let _ = std::fs::remove_file(&temp_link);

    #[cfg(unix)]
    std::os::unix::fs::symlink(target, &temp_link)?;

    std::fs::rename(&temp_link, symlink)?;

    if let Some(prev_name) = &previous {
        let new_name = target
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        if prev_name != &new_name && artifacts_dir.is_dir() {
            let _ = std::fs::write(
                artifacts_dir.join(PREVIOUS_MARKER),
                format!("{prev_name}\n"),
            );
        }
    }

    Ok(previous)
}

pub async fn switch_build(
    cfg: &AgentConfig,
    client: &Client,
    build: &str,
    restart: bool,
    auto_rollback: bool,
) -> Result<SwitchOutcome> {
    validate_build_name(build)?;
    let target_dir = cfg.artifacts_dir.join(build);
    let previous = atomic_symlink_swap(&cfg.server_symlink, &target_dir, &cfg.artifacts_dir)?;

    if !restart {
        return Ok(SwitchOutcome {
            ok: true,
            previous_build: previous,
            active_build: Some(build.to_string()),
            rolled_back: false,
            message: format!("symlink pointed to {build} without restart"),
        });
    }

    let outcome = execute_control(cfg, ControlAction::Restart).await;
    if outcome.ok && wait_server_healthy(cfg, client).await {
        return Ok(SwitchOutcome {
            ok: true,
            previous_build: previous,
            active_build: Some(build.to_string()),
            rolled_back: false,
            message: format!("switched to {build} and verified server health"),
        });
    }

    if auto_rollback && let Some(prev_build) = previous.clone() {
        let prev_dir = cfg.artifacts_dir.join(&prev_build);
        if prev_dir.is_dir()
            && atomic_symlink_swap(&cfg.server_symlink, &prev_dir, &cfg.artifacts_dir).is_ok()
        {
            let _ = execute_control(cfg, ControlAction::Restart).await;
            return Ok(SwitchOutcome {
                ok: false,
                previous_build: Some(build.to_string()),
                active_build: Some(prev_build.clone()),
                rolled_back: true,
                message: format!("healthcheck failed for {build}; rolled back to {prev_build}"),
            });
        }
    }

    Ok(SwitchOutcome {
        ok: false,
        previous_build: previous,
        active_build: current_build(&cfg.server_symlink),
        rolled_back: false,
        message: format!("failed to start or verify {build}: {}", outcome.stderr),
    })
}

pub async fn rollback_build(cfg: &AgentConfig, client: &Client) -> Result<SwitchOutcome> {
    let prev =
        previous_build(&cfg.artifacts_dir).context("no previous build recorded for rollback")?;
    switch_build(cfg, client, &prev, true, false).await
}

pub async fn install_from_url(
    cfg: &AgentConfig,
    client: &Client,
    build: &str,
    url: &str,
    restart: bool,
    auto_rollback: bool,
) -> Result<SwitchOutcome> {
    validate_build_name(build)?;
    if !url.starts_with("https://") {
        bail!("artifact download URL must use https://");
    }

    std::fs::create_dir_all(&cfg.artifacts_dir)?;
    let final_dir = cfg.artifacts_dir.join(build);
    if final_dir.exists() {
        return switch_build(cfg, client, build, restart, auto_rollback).await;
    }

    let staging = cfg
        .artifacts_dir
        .join(format!(".staging-{build}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&staging);
    std::fs::create_dir_all(&staging)?;

    let archive_path = staging.join("artifact.tar");
    let extract_dir = staging.join("extracted");
    std::fs::create_dir_all(&extract_dir)?;

    let result: Result<()> = async {
        let bytes = client
            .get(url)
            .send()
            .await?
            .error_for_status()?
            .bytes()
            .await?;
        tokio::fs::write(&archive_path, &bytes).await?;

        let status = Command::new("tar")
            .args([
                "-xf",
                archive_path.to_str().context("non-utf8 archive path")?,
                "-C",
                extract_dir.to_str().context("non-utf8 extract path")?,
            ])
            .status()
            .await?;

        if !status.success() {
            bail!("tar extraction failed with status {status}");
        }

        std::fs::rename(&extract_dir, &final_dir)?;
        Ok(())
    }
    .await;

    let _ = std::fs::remove_dir_all(&staging);
    result?;

    switch_build(cfg, client, build, restart, auto_rollback).await
}

async fn wait_server_healthy(cfg: &AgentConfig, client: &Client) -> bool {
    let deadline = Instant::now() + Duration::from_secs(cfg.healthcheck_timeout_secs.max(5));
    let dynamic_url = format!("{}/dynamic.json", cfg.fx_http_url.trim_end_matches('/'));

    while Instant::now() < deadline {
        let svc = query_service(&cfg.systemd_service).await;
        if svc.online
            && let Ok(resp) = client
                .get(&dynamic_url)
                .timeout(Duration::from_secs(2))
                .send()
                .await
            && resp.status().is_success()
        {
            return true;
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_build_names_against_traversal() {
        assert!(validate_build_name("b182").is_ok());
        assert!(validate_build_name("38435-linux").is_ok());
        assert!(validate_build_name("../etc").is_err());
        assert!(validate_build_name("b182/sub").is_err());
        assert!(validate_build_name("").is_err());
    }

    #[test]
    fn performs_atomic_symlink_swap_and_tracks_previous() {
        let base = std::env::temp_dir().join(format!("rageops-agent-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let artifacts = base.join("artifacts");
        let b170 = artifacts.join("b170");
        let b182 = artifacts.join("b182");
        let symlink = base.join("server");
        std::fs::create_dir_all(&b170).unwrap();
        std::fs::create_dir_all(&b182).unwrap();

        let prev1 = atomic_symlink_swap(&symlink, &b170, &artifacts).unwrap();
        assert_eq!(prev1, None);
        assert_eq!(current_build(&symlink).as_deref(), Some("b170"));

        let prev2 = atomic_symlink_swap(&symlink, &b182, &artifacts).unwrap();
        assert_eq!(prev2.as_deref(), Some("b170"));
        assert_eq!(current_build(&symlink).as_deref(), Some("b182"));
        assert_eq!(previous_build(&artifacts).as_deref(), Some("b170"));

        let _ = std::fs::remove_dir_all(&base);
    }
}
