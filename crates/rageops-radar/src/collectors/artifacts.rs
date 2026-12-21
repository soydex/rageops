use crate::collectors::CollectorContext;
use anyhow::Result;
use chrono::{DateTime, Utc};
use rageops_core::{ArtifactRecord, Platform, RadarEvent};
use serde::Deserialize;

const LINUX_CHANGELOG_URL: &str =
    "https://changelogs-live.fivem.net/api/changelog/versions/linux/server";
const WIN32_CHANGELOG_URL: &str =
    "https://changelogs-live.fivem.net/api/changelog/versions/win32/server";
const GITHUB_COMMITS_URL: &str = "https://api.github.com/repos/citizenfx/fivem/commits?per_page=15";

#[derive(Debug, Deserialize)]
struct ChangelogVersions {
    recommended: Option<String>,
    recommended_download: Option<String>,
    recommended_txadmin: Option<String>,
    latest: Option<String>,
    latest_download: Option<String>,
    latest_txadmin: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GitHubCommit {
    sha: String,
    html_url: String,
    commit: GitHubCommitInner,
}

#[derive(Debug, Deserialize)]
struct GitHubCommitInner {
    message: String,
    author: Option<GitHubCommitAuthor>,
}

#[derive(Debug, Deserialize)]
struct GitHubCommitAuthor {
    date: Option<String>,
}

pub async fn collect(ctx: &CollectorContext) -> Result<u64> {
    let mut inserted = 0u64;

    for (os, url) in [
        ("linux", LINUX_CHANGELOG_URL),
        ("win32", WIN32_CHANGELOG_URL),
    ] {
        let versions: ChangelogVersions = ctx
            .client
            .get(url)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        inserted += process_channel(
            ctx,
            os,
            "recommended",
            versions.recommended,
            versions.recommended_download,
            versions.recommended_txadmin,
        )
        .await?;
        inserted += process_channel(
            ctx,
            os,
            "latest",
            versions.latest,
            versions.latest_download,
            versions.latest_txadmin,
        )
        .await?;
    }

    inserted += collect_github_commits(ctx).await?;

    Ok(inserted)
}

async fn process_channel(
    ctx: &CollectorContext,
    os: &str,
    channel: &str,
    build: Option<String>,
    download_url: Option<String>,
    txadmin_version: Option<String>,
) -> Result<u64> {
    let Some(build) = build
        .map(|b| b.trim().to_string())
        .filter(|b| !b.is_empty())
    else {
        return Ok(0);
    };

    let record = ArtifactRecord {
        id: format!("fivem:{os}:{channel}:{build}"),
        platform: Platform::FivemLegacy,
        channel: channel.to_string(),
        build: build.clone(),
        os: os.to_string(),
        download_url,
        txadmin_version,
        commit_sha: None,
        summary: Some(format!("Cfx.re {os} {channel} artifact {build}")),
        discovered_at: Utc::now(),
    };

    if ctx.db.insert_artifact_if_new(&record)? {
        let _ = ctx.events.send(RadarEvent::NewArtifact(record.clone()));
        ctx.notifier.notify_artifact(&record).await;
        return Ok(1);
    }

    Ok(0)
}

async fn collect_github_commits(ctx: &CollectorContext) -> Result<u64> {
    let mut req = ctx
        .client
        .get(GITHUB_COMMITS_URL)
        .header("Accept", "application/vnd.github+json");
    if let Some(token) = &ctx.github_token {
        req = req.bearer_auth(token);
    }

    let resp = req.send().await?;
    if !resp.status().is_success() {
        return Ok(0);
    }

    let commits: Vec<GitHubCommit> = resp.json().await?;
    let mut inserted = 0u64;

    for commit in commits {
        let first_line = commit
            .commit
            .message
            .lines()
            .next()
            .unwrap_or_default()
            .trim()
            .to_string();
        let lower = commit.commit.message.to_ascii_lowercase();

        let platform = classify_commit_platform(&lower);
        let is_notable = matches!(platform, Platform::FivemEnhanced | Platform::Sixm)
            || lower.contains("cfx-server")
            || lower.contains("onesync")
            || lower.contains("native")
            || lower.contains("dotnet")
            || lower.contains("gen9")
            || lower.contains("server");

        if !is_notable {
            continue;
        }

        let short_sha = commit.sha.chars().take(10).collect::<String>();
        let discovered_at = commit
            .commit
            .author
            .and_then(|a| a.date)
            .and_then(|d| DateTime::parse_from_rfc3339(&d).ok())
            .map(|dt| dt.with_timezone(&Utc))
            .unwrap_or_else(Utc::now);

        let record = ArtifactRecord {
            id: format!("github:citizenfx/fivem:{}", commit.sha),
            platform,
            channel: "commit".to_string(),
            build: short_sha,
            os: "source".to_string(),
            download_url: Some(commit.html_url),
            txadmin_version: None,
            commit_sha: Some(commit.sha),
            summary: Some(first_line),
            discovered_at,
        };

        if ctx.db.insert_artifact_if_new(&record)? {
            let _ = ctx.events.send(RadarEvent::NewArtifact(record.clone()));
            if matches!(record.platform, Platform::Sixm | Platform::FivemEnhanced) {
                ctx.notifier.notify_artifact(&record).await;
            }
            inserted += 1;
        }
    }

    Ok(inserted)
}

fn classify_commit_platform(message_lower: &str) -> Platform {
    if message_lower.contains("gta6")
        || message_lower.contains("sixm")
        || message_lower.contains("leonida")
        || message_lower.contains("project rome")
    {
        return Platform::Sixm;
    }
    if message_lower.contains("gen9")
        || message_lower.contains("enhanced")
        || message_lower.contains("cfx-server")
        || message_lower.contains("net10")
    {
        return Platform::FivemEnhanced;
    }
    if message_lower.contains("rdr3") || message_lower.contains("redm") {
        return Platform::Redm;
    }
    Platform::FivemLegacy
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_commits_by_target_platform() {
        assert_eq!(
            classify_commit_platform("feat(gen9): support enhanced native bridge"),
            Platform::FivemEnhanced
        );
        assert_eq!(
            classify_commit_platform("chore: prepare gta6 / sixm schema"),
            Platform::Sixm
        );
        assert_eq!(
            classify_commit_platform("fix(rdr3): ped sync regression"),
            Platform::Redm
        );
        assert_eq!(
            classify_commit_platform("fix(net): patch routing bucket edge case"),
            Platform::FivemLegacy
        );
    }
}
