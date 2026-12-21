use crate::collectors::CollectorContext;
use anyhow::Result;
use chrono::Utc;
use rageops_core::{NativeChangeKind, RadarEvent, diff_catalogs, parse_natives_json};

const CFX_NATIVES_URL: &str = "https://runtime.fivem.net/doc/natives_cfx.json";
const GTAV_NATIVES_URL: &str = "https://runtime.fivem.net/doc/natives.json";

pub async fn collect(ctx: &CollectorContext) -> Result<u64> {
    let mut total_diffs = 0u64;

    for (source, url) in [("cfx", CFX_NATIVES_URL), ("gtav", GTAV_NATIVES_URL)] {
        let body = ctx
            .client
            .get(url)
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?;

        let current = parse_natives_json(&body)?;
        let now = Utc::now();
        let snapshot_id = format!("{source}-{}", now.format("%Y%m%d%H%M%S"));

        let previous = ctx.db.load_native_snapshot(source)?;
        let diffs = match &previous {
            Some((_, prev_catalog)) => {
                diff_catalogs(source, &snapshot_id, prev_catalog, &current, now)
            }
            None => Vec::new(),
        };

        let should_persist = previous.is_none() || !diffs.is_empty();
        if should_persist {
            ctx.db
                .save_native_snapshot_and_diffs(source, &snapshot_id, &current, &diffs, now)?;
        }

        if !diffs.is_empty() {
            let added = diffs
                .iter()
                .filter(|d| d.kind == NativeChangeKind::Added)
                .count();
            let removed = diffs
                .iter()
                .filter(|d| d.kind == NativeChangeKind::Removed)
                .count();
            let changed = diffs.len() - added - removed;

            let _ = ctx.events.send(RadarEvent::NativeDiffBatch {
                source: source.to_string(),
                snapshot_id: snapshot_id.clone(),
                added,
                removed,
                changed,
            });
            ctx.notifier
                .notify_native_diffs(source, &snapshot_id, &diffs)
                .await;
            total_diffs += diffs.len() as u64;
        }
    }

    Ok(total_diffs)
}
