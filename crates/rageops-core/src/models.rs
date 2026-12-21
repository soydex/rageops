use crate::platform::Platform;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ArtifactRecord {
    pub id: String,
    pub platform: Platform,
    pub channel: String,
    pub build: String,
    pub os: String,
    pub download_url: Option<String>,
    pub txadmin_version: Option<String>,
    pub commit_sha: Option<String>,
    pub summary: Option<String>,
    pub discovered_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NativeParam {
    pub name: String,
    #[serde(rename = "type")]
    pub param_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NativeEntry {
    pub namespace: String,
    pub hash: String,
    pub name: String,
    pub params: Vec<NativeParam>,
    pub return_type: String,
    pub api_set: Option<String>,
    pub description: Option<String>,
}

impl NativeEntry {
    pub fn signature(&self) -> String {
        let args = self
            .params
            .iter()
            .map(|p| format!("{} {}", p.param_type, p.name))
            .collect::<Vec<_>>()
            .join(", ");
        format!("{}({}) -> {}", self.name, args, self.return_type)
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum NativeChangeKind {
    Added,
    Removed,
    Renamed,
    SignatureChanged,
}

impl NativeChangeKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Added => "added",
            Self::Removed => "removed",
            Self::Renamed => "renamed",
            Self::SignatureChanged => "signature_changed",
        }
    }

    pub fn from_str_lossy(value: &str) -> Self {
        match value {
            "added" => Self::Added,
            "removed" => Self::Removed,
            "renamed" => Self::Renamed,
            _ => Self::SignatureChanged,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NativeDiff {
    pub source: String,
    pub snapshot_id: String,
    pub namespace: String,
    pub hash: String,
    pub kind: NativeChangeKind,
    pub old_name: Option<String>,
    pub new_name: Option<String>,
    pub old_signature: Option<String>,
    pub new_signature: Option<String>,
    pub detected_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ForumAnnouncement {
    pub topic_id: i64,
    pub title: String,
    pub slug: String,
    pub url: String,
    pub category: String,
    pub tags: Vec<String>,
    pub relevance_score: u32,
    pub matched_keywords: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub discovered_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RankedCount {
    pub key: String,
    pub count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EcosystemSnapshot {
    pub captured_at: DateTime<Utc>,
    pub total_servers: u64,
    pub total_players: u64,
    pub fr_servers: u64,
    pub fr_players: u64,
    pub by_platform_servers: BTreeMap<String, u64>,
    pub by_platform_players: BTreeMap<String, u64>,
    pub fr_by_platform_servers: BTreeMap<String, u64>,
    pub fr_by_platform_players: BTreeMap<String, u64>,
    pub top_builds: Vec<RankedCount>,
    pub top_tags: Vec<RankedCount>,
    pub top_resources: Vec<RankedCount>,
    pub decode_errors: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AgentTelemetryReport {
    pub agent_id: String,
    pub platform: Platform,
    pub server_build: String,
    pub players_online: u32,
    pub tick_rate_hz: Option<f32>,
    pub tick_p95_ms: Option<f32>,
    pub cpu_percent: Option<f32>,
    pub memory_mb: Option<u64>,
    pub uptime_secs: u64,
    pub crashes_24h: u32,
    pub reported_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BuildStabilitySummary {
    pub platform: Platform,
    pub server_build: String,
    pub reporting_agents: u64,
    pub total_reports: u64,
    pub avg_tick_p95_ms: Option<f64>,
    pub avg_cpu_percent: Option<f64>,
    pub total_crashes_24h: u64,
    pub stability_score: f64,
    pub last_seen_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload", rename_all = "snake_case")]
pub enum RadarEvent {
    NewArtifact(ArtifactRecord),
    NativeDiffBatch {
        source: String,
        snapshot_id: String,
        added: usize,
        removed: usize,
        changed: usize,
    },
    NewAnnouncement(ForumAnnouncement),
    EcosystemUpdated(EcosystemSnapshot),
}
