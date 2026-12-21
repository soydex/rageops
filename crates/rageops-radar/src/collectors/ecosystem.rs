use crate::collectors::CollectorContext;
use anyhow::Result;
use chrono::Utc;
use rageops_core::{
    ArtifactRecord, EcosystemSnapshot, MasterServer, Platform, RadarEvent, RankedCount,
    classify_server, decode_stream, is_french_server,
};
use std::collections::{BTreeMap, HashMap};

const STREAM_REDIR_URL: &str = "https://frontend.cfx-services.net/api/servers/streamRedir/";

pub async fn collect(ctx: &CollectorContext) -> Result<u64> {
    let bytes = ctx
        .client
        .get(STREAM_REDIR_URL)
        .send()
        .await?
        .error_for_status()?
        .bytes()
        .await?;

    let decoded = decode_stream(&bytes);
    let (snapshot, discovered_builds) = aggregate_servers(&decoded.servers, decoded.decode_errors);

    ctx.db.insert_ecosystem_snapshot(&snapshot)?;
    let _ = ctx.db.prune_old_records(90, 30);
    let _ = ctx
        .events
        .send(RadarEvent::EcosystemUpdated(snapshot.clone()));

    for ((platform, build), count) in discovered_builds {
        let min_servers = if platform == Platform::Sixm { 1 } else { 5 };
        if count < min_servers {
            continue;
        }
        let record = ArtifactRecord {
            id: format!("ecosystem:{}:{build}", platform.as_str()),
            platform,
            channel: "early-access".to_string(),
            build: build.clone(),
            os: "multi".to_string(),
            download_url: None,
            txadmin_version: None,
            commit_sha: None,
            summary: Some(format!(
                "Observed on {count} live {} servers via master list",
                platform.as_str()
            )),
            discovered_at: Utc::now(),
        };
        if ctx.db.insert_artifact_if_new(&record)? {
            let _ = ctx.events.send(RadarEvent::NewArtifact(record.clone()));
            ctx.notifier.notify_artifact(&record).await;
        }
    }

    Ok(snapshot.total_servers)
}

pub fn aggregate_servers(
    servers: &[MasterServer],
    decode_errors: u64,
) -> (EcosystemSnapshot, HashMap<(Platform, String), u64>) {
    let mut total_players = 0u64;
    let mut fr_servers = 0u64;
    let mut fr_players = 0u64;

    let mut by_platform_servers: BTreeMap<String, u64> = BTreeMap::new();
    let mut by_platform_players: BTreeMap<String, u64> = BTreeMap::new();
    let mut fr_by_platform_servers: BTreeMap<String, u64> = BTreeMap::new();
    let mut fr_by_platform_players: BTreeMap<String, u64> = BTreeMap::new();

    let mut build_counts: HashMap<String, u64> = HashMap::new();
    let mut tag_counts: HashMap<String, u64> = HashMap::new();
    let mut resource_counts: HashMap<String, u64> = HashMap::new();
    let mut nextgen_builds: HashMap<(Platform, String), u64> = HashMap::new();

    for srv in servers {
        let players = srv.data.clients.max(0) as u64;
        let platform = classify_server(&srv.data.server, &srv.data.vars);
        let pkey = platform.as_str().to_string();
        let french = is_french_server(&srv.data.hostname, &srv.data.vars);

        total_players += players;
        *by_platform_servers.entry(pkey.clone()).or_insert(0) += 1;
        *by_platform_players.entry(pkey.clone()).or_insert(0) += players;

        if french {
            fr_servers += 1;
            fr_players += players;
            *fr_by_platform_servers.entry(pkey.clone()).or_insert(0) += 1;
            *fr_by_platform_players.entry(pkey).or_insert(0) += players;
        }

        if let Some(build) = extract_build_label(&srv.data.server) {
            *build_counts.entry(build.clone()).or_insert(0) += 1;
            if matches!(platform, Platform::FivemEnhanced | Platform::Sixm) {
                *nextgen_builds.entry((platform, build)).or_insert(0) += 1;
            }
        }

        if let Some(tags) = srv.data.vars.get("tags") {
            for tag in tags.split(',') {
                let clean = tag.trim().to_ascii_lowercase();
                if clean.len() >= 2 && clean.len() <= 32 {
                    *tag_counts.entry(clean).or_insert(0) += 1;
                }
            }
        }

        for res in &srv.data.resources {
            let trimmed = res.trim();
            if !trimmed.is_empty() && !is_builtin_resource(trimmed) {
                *resource_counts.entry(trimmed.to_string()).or_insert(0) += 1;
            }
        }
    }

    let snapshot = EcosystemSnapshot {
        captured_at: Utc::now(),
        total_servers: servers.len() as u64,
        total_players,
        fr_servers,
        fr_players,
        by_platform_servers,
        by_platform_players,
        fr_by_platform_servers,
        fr_by_platform_players,
        top_builds: top_n(build_counts, 15),
        top_tags: top_n(tag_counts, 25),
        top_resources: top_n(resource_counts, 25),
        decode_errors,
    };

    (snapshot, nextgen_builds)
}

fn extract_build_label(server_str: &str) -> Option<String> {
    let s = server_str.trim();
    if s.is_empty() {
        return None;
    }
    for token in s.split_whitespace() {
        if token.starts_with("v1.0.0.") {
            return Some(token.trim_start_matches("v1.0.0.").to_string());
        }
        if token.starts_with('b')
            && token.len() >= 3
            && token[1..].chars().all(|c| c.is_ascii_digit())
        {
            return Some(token.to_string());
        }
    }
    Some(s.chars().take(48).collect())
}

fn is_builtin_resource(name: &str) -> bool {
    matches!(
        name,
        "hardcap"
            | "sessionmanager"
            | "mapmanager"
            | "spawnmanager"
            | "chat"
            | "basic-gamemode"
            | "baseevents"
            | "rconlog"
            | "monitor"
            | "webpack"
            | "yarn"
            | "_cfx_internal"
    )
}

fn top_n(map: HashMap<String, u64>, limit: usize) -> Vec<RankedCount> {
    let mut entries: Vec<RankedCount> = map
        .into_iter()
        .map(|(key, count)| RankedCount { key, count })
        .collect();
    entries.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.key.cmp(&b.key)));
    entries.truncate(limit);
    entries
}

#[cfg(test)]
mod tests {
    use super::*;
    use rageops_core::MasterServerData;

    #[test]
    fn aggregates_platform_and_french_metrics() {
        let mut fr_vars = HashMap::new();
        fr_vars.insert("locale".into(), "fr-FR".into());
        fr_vars.insert("gamename".into(), "gta5enhanced".into());
        fr_vars.insert("tags".into(), "roleplay, fr, hub".into());

        let mut us_vars = HashMap::new();
        us_vars.insert("locale".into(), "en-US".into());
        us_vars.insert("gamename".into(), "gta5".into());
        us_vars.insert("sv_enforceGameBuild".into(), "3407".into());
        us_vars.insert("tags".into(), "roleplay, qbcore".into());

        let servers = vec![
            MasterServer {
                endpoint: "fr1".into(),
                data: MasterServerData {
                    clients: 24,
                    hostname: "Example Hub".into(),
                    server: "FXServer-early-access b182 linux".into(),
                    resources: vec!["oxmysql".into(), "chat".into()],
                    vars: fr_vars,
                    ..Default::default()
                },
            },
            MasterServer {
                endpoint: "us1".into(),
                data: MasterServerData {
                    clients: 120,
                    hostname: "US RP".into(),
                    server: "FXServer-master SERVER v1.0.0.38435 linux".into(),
                    resources: vec!["oxmysql".into(), "qb-core".into()],
                    vars: us_vars,
                    ..Default::default()
                },
            },
        ];

        let (snap, nextgen) = aggregate_servers(&servers, 0);
        assert_eq!(snap.total_servers, 2);
        assert_eq!(snap.total_players, 144);
        assert_eq!(snap.fr_servers, 1);
        assert_eq!(snap.fr_players, 24);
        assert_eq!(snap.by_platform_servers.get("fivem-enhanced"), Some(&1));
        assert_eq!(snap.by_platform_servers.get("fivem-legacy"), Some(&1));
        assert_eq!(snap.top_tags[0].key, "roleplay");
        assert_eq!(snap.top_tags[0].count, 2);
        assert_eq!(
            nextgen.get(&(Platform::FivemEnhanced, "b182".into())),
            Some(&1)
        );
    }
}
