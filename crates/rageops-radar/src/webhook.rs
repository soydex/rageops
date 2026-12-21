use rageops_core::{ArtifactRecord, ForumAnnouncement, NativeChangeKind, NativeDiff};
use reqwest::Client;
use serde_json::json;
use tracing::warn;

#[derive(Clone)]
pub struct DiscordNotifier {
    client: Client,
    webhook_url: Option<String>,
}

impl DiscordNotifier {
    pub fn new(client: Client, webhook_url: Option<String>) -> Self {
        Self {
            client,
            webhook_url,
        }
    }

    pub async fn notify_artifact(&self, artifact: &ArtifactRecord) {
        let Some(url) = &self.webhook_url else {
            return;
        };

        let mut fields = vec![
            json!({"name": "Platform", "value": artifact.platform.as_str(), "inline": true}),
            json!({"name": "Channel", "value": artifact.channel, "inline": true}),
            json!({"name": "Build", "value": artifact.build, "inline": true}),
            json!({"name": "OS", "value": artifact.os, "inline": true}),
        ];
        if let Some(tx) = &artifact.txadmin_version {
            fields.push(json!({"name": "txAdmin", "value": tx, "inline": true}));
        }
        if let Some(dl) = &artifact.download_url {
            fields.push(json!({"name": "Artifact", "value": dl, "inline": false}));
        }

        let payload = json!({
            "embeds": [{
                "title": format!("New RAGE / Cfx Build: {}", artifact.build),
                "description": artifact.summary.clone().unwrap_or_default(),
                "color": 0x7C3AED,
                "fields": fields,
                "footer": {"text": "rageops-radar"},
                "timestamp": artifact.discovered_at.to_rfc3339(),
            }]
        });

        self.send(url, payload).await;
    }

    pub async fn notify_native_diffs(&self, source: &str, snapshot_id: &str, diffs: &[NativeDiff]) {
        let Some(url) = &self.webhook_url else {
            return;
        };
        if diffs.is_empty() {
            return;
        }

        let added = diffs
            .iter()
            .filter(|d| d.kind == NativeChangeKind::Added)
            .count();
        let removed = diffs
            .iter()
            .filter(|d| d.kind == NativeChangeKind::Removed)
            .count();
        let changed = diffs.len() - added - removed;

        let preview = diffs
            .iter()
            .take(8)
            .map(|d| {
                let label = d
                    .new_name
                    .as_deref()
                    .or(d.old_name.as_deref())
                    .unwrap_or(&d.hash);
                format!("- `{}` **{}::{}**", d.kind.as_str(), d.namespace, label)
            })
            .collect::<Vec<_>>()
            .join("\n");

        let payload = json!({
            "embeds": [{
                "title": format!("Native Catalog Diff ({source})"),
                "description": format!("Snapshot `{snapshot_id}`\n+{added} added / -{removed} removed / ~{changed} changed\n\n{preview}"),
                "color": 0x10B981,
                "footer": {"text": "rageops-radar"},
            }]
        });

        self.send(url, payload).await;
    }

    pub async fn notify_announcement(&self, post: &ForumAnnouncement) {
        let Some(url) = &self.webhook_url else {
            return;
        };

        let payload = json!({
            "embeds": [{
                "title": post.title,
                "url": post.url,
                "description": format!(
                    "Category: **{}** | Relevance: **{}**\nKeywords: `{}`",
                    post.category,
                    post.relevance_score,
                    post.matched_keywords.join(", ")
                ),
                "color": 0xF59E0B,
                "footer": {"text": "rageops-radar"},
                "timestamp": post.created_at.to_rfc3339(),
            }]
        });

        self.send(url, payload).await;
    }

    async fn send(&self, url: &str, payload: serde_json::Value) {
        match self.client.post(url).json(&payload).send().await {
            Ok(resp) if resp.status().is_success() => {}
            Ok(resp) => warn!(status = %resp.status(), "discord webhook rejected payload"),
            Err(err) => warn!(error = %err, "discord webhook request failed"),
        }
    }
}
