use anyhow::Result;
use chrono::{DateTime, Utc};
use rageops_core::diff::NativeCatalog;
use rageops_core::{
    AgentTelemetryReport, ArtifactRecord, BuildStabilitySummary, EcosystemSnapshot,
    ForumAnnouncement, NativeChangeKind, NativeDiff, NativeEntry, Platform, RankedCount,
};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectorStatus {
    pub name: String,
    pub last_run_at: DateTime<Utc>,
    pub last_success_at: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
    pub items_processed: u64,
}

#[derive(Clone)]
pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

impl Database {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)?;
        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        db.init()?;
        Ok(db)
    }

    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        db.init()?;
        Ok(db)
    }

    fn init(&self) -> Result<()> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA busy_timeout = 15000;
             PRAGMA foreign_keys = ON;

             CREATE TABLE IF NOT EXISTS artifacts (
                 id TEXT PRIMARY KEY,
                 platform TEXT NOT NULL,
                 channel TEXT NOT NULL,
                 build TEXT NOT NULL,
                 os TEXT NOT NULL,
                 download_url TEXT,
                 txadmin_version TEXT,
                 commit_sha TEXT,
                 summary TEXT,
                 discovered_at TEXT NOT NULL
             );
             CREATE INDEX IF NOT EXISTS idx_artifacts_discovered
                 ON artifacts (discovered_at DESC);
             CREATE INDEX IF NOT EXISTS idx_artifacts_platform
                 ON artifacts (platform, discovered_at DESC);

             CREATE TABLE IF NOT EXISTS native_snapshots (
                 source TEXT PRIMARY KEY,
                 snapshot_id TEXT NOT NULL,
                 catalog_json TEXT NOT NULL,
                 native_count INTEGER NOT NULL,
                 updated_at TEXT NOT NULL
             );

             CREATE TABLE IF NOT EXISTS native_entries (
                 source TEXT NOT NULL,
                 namespace TEXT NOT NULL,
                 hash TEXT NOT NULL,
                 name TEXT NOT NULL,
                 signature TEXT NOT NULL,
                 api_set TEXT,
                 description TEXT,
                 entry_json TEXT NOT NULL,
                 PRIMARY KEY (source, namespace, hash)
             );
             CREATE INDEX IF NOT EXISTS idx_native_entries_name
                 ON native_entries (name);

             CREATE TABLE IF NOT EXISTS native_diffs (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 source TEXT NOT NULL,
                 snapshot_id TEXT NOT NULL,
                 namespace TEXT NOT NULL,
                 hash TEXT NOT NULL,
                 kind TEXT NOT NULL,
                 old_name TEXT,
                 new_name TEXT,
                 old_signature TEXT,
                 new_signature TEXT,
                 detected_at TEXT NOT NULL
             );
             CREATE INDEX IF NOT EXISTS idx_native_diffs_detected
                 ON native_diffs (detected_at DESC);

             CREATE TABLE IF NOT EXISTS announcements (
                 topic_id INTEGER PRIMARY KEY,
                 title TEXT NOT NULL,
                 slug TEXT NOT NULL,
                 url TEXT NOT NULL,
                 category TEXT NOT NULL,
                 tags_json TEXT NOT NULL,
                 relevance_score INTEGER NOT NULL,
                 matched_keywords_json TEXT NOT NULL,
                 created_at TEXT NOT NULL,
                 discovered_at TEXT NOT NULL
             );
             CREATE INDEX IF NOT EXISTS idx_announcements_created
                 ON announcements (created_at DESC);

             CREATE TABLE IF NOT EXISTS ecosystem_snapshots (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 captured_at TEXT NOT NULL,
                 total_servers INTEGER NOT NULL,
                 total_players INTEGER NOT NULL,
                 fr_servers INTEGER NOT NULL,
                 fr_players INTEGER NOT NULL,
                 by_platform_servers_json TEXT NOT NULL,
                 by_platform_players_json TEXT NOT NULL,
                 fr_by_platform_servers_json TEXT NOT NULL,
                 fr_by_platform_players_json TEXT NOT NULL,
                 top_builds_json TEXT NOT NULL,
                 top_tags_json TEXT NOT NULL DEFAULT '[]',
                 top_resources_json TEXT NOT NULL,
                 decode_errors INTEGER NOT NULL
             );
             CREATE INDEX IF NOT EXISTS idx_ecosystem_captured
                 ON ecosystem_snapshots (captured_at DESC);

             CREATE TABLE IF NOT EXISTS agent_telemetry (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 agent_id TEXT NOT NULL,
                 platform TEXT NOT NULL,
                 server_build TEXT NOT NULL,
                 players_online INTEGER NOT NULL,
                 tick_rate_hz REAL,
                 tick_p95_ms REAL,
                 cpu_percent REAL,
                 memory_mb INTEGER,
                 uptime_secs INTEGER NOT NULL,
                 crashes_24h INTEGER NOT NULL,
                 reported_at TEXT NOT NULL
             );
             CREATE INDEX IF NOT EXISTS idx_agent_telemetry_build
                 ON agent_telemetry (platform, server_build, reported_at DESC);

             CREATE TABLE IF NOT EXISTS collector_runs (
                 name TEXT PRIMARY KEY,
                 last_run_at TEXT NOT NULL,
                 last_success_at TEXT,
                 last_error TEXT,
                 items_processed INTEGER NOT NULL
             );",
        )?;
        Ok(())
    }

    pub fn insert_artifact_if_new(&self, record: &ArtifactRecord) -> Result<bool> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let rows = conn.execute(
            "INSERT OR IGNORE INTO artifacts
             (id, platform, channel, build, os, download_url, txadmin_version, commit_sha, summary, discovered_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                record.id,
                record.platform.as_str(),
                record.channel,
                record.build,
                record.os,
                record.download_url,
                record.txadmin_version,
                record.commit_sha,
                record.summary,
                record.discovered_at.to_rfc3339(),
            ],
        )?;
        Ok(rows > 0)
    }

    pub fn list_artifacts(
        &self,
        platform: Option<Platform>,
        limit: usize,
    ) -> Result<Vec<ArtifactRecord>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut results = Vec::new();
        let limit_i64 = limit.clamp(1, 200) as i64;

        let map_row = |row: &rusqlite::Row<'_>| -> rusqlite::Result<ArtifactRecord> {
            let platform_str: String = row.get(1)?;
            let discovered_str: String = row.get(9)?;
            Ok(ArtifactRecord {
                id: row.get(0)?,
                platform: Platform::from_str_lossy(&platform_str),
                channel: row.get(2)?,
                build: row.get(3)?,
                os: row.get(4)?,
                download_url: row.get(5)?,
                txadmin_version: row.get(6)?,
                commit_sha: row.get(7)?,
                summary: row.get(8)?,
                discovered_at: parse_dt(&discovered_str),
            })
        };

        if let Some(p) = platform {
            let mut stmt = conn.prepare(
                "SELECT id, platform, channel, build, os, download_url, txadmin_version, commit_sha, summary, discovered_at
                 FROM artifacts
                 WHERE platform = ?1
                 ORDER BY discovered_at DESC
                 LIMIT ?2",
            )?;
            let iter = stmt.query_map(params![p.as_str(), limit_i64], map_row)?;
            for item in iter {
                results.push(item?);
            }
        } else {
            let mut stmt = conn.prepare(
                "SELECT id, platform, channel, build, os, download_url, txadmin_version, commit_sha, summary, discovered_at
                 FROM artifacts
                 ORDER BY discovered_at DESC
                 LIMIT ?1",
            )?;
            let iter = stmt.query_map(params![limit_i64], map_row)?;
            for item in iter {
                results.push(item?);
            }
        }
        Ok(results)
    }

    pub fn load_native_snapshot(&self, source: &str) -> Result<Option<(String, NativeCatalog)>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let row: Option<(String, String)> = conn
            .query_row(
                "SELECT snapshot_id, catalog_json FROM native_snapshots WHERE source = ?1",
                params![source],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;

        match row {
            Some((snapshot_id, json)) => {
                let catalog: NativeCatalog = serde_json::from_str(&json)?;
                Ok(Some((snapshot_id, catalog)))
            }
            None => Ok(None),
        }
    }

    pub fn save_native_snapshot_and_diffs(
        &self,
        source: &str,
        snapshot_id: &str,
        catalog: &NativeCatalog,
        diffs: &[NativeDiff],
        updated_at: DateTime<Utc>,
    ) -> Result<()> {
        let mut conn = self.conn.lock().expect("db mutex poisoned");
        let tx = conn.transaction()?;

        let catalog_json = serde_json::to_string(catalog)?;
        tx.execute(
            "INSERT INTO native_snapshots (source, snapshot_id, catalog_json, native_count, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(source) DO UPDATE SET
                 snapshot_id = excluded.snapshot_id,
                 catalog_json = excluded.catalog_json,
                 native_count = excluded.native_count,
                 updated_at = excluded.updated_at",
            params![
                source,
                snapshot_id,
                catalog_json,
                catalog.len() as i64,
                updated_at.to_rfc3339(),
            ],
        )?;

        tx.execute(
            "DELETE FROM native_entries WHERE source = ?1",
            params![source],
        )?;
        {
            let mut stmt = tx.prepare(
                "INSERT INTO native_entries
                 (source, namespace, hash, name, signature, api_set, description, entry_json)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            )?;
            for entry in catalog.values() {
                stmt.execute(params![
                    source,
                    entry.namespace,
                    entry.hash,
                    entry.name,
                    entry.signature(),
                    entry.api_set,
                    entry.description,
                    serde_json::to_string(entry)?,
                ])?;
            }
        }

        if !diffs.is_empty() {
            let mut stmt = tx.prepare(
                "INSERT INTO native_diffs
                 (source, snapshot_id, namespace, hash, kind, old_name, new_name, old_signature, new_signature, detected_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            )?;
            for diff in diffs {
                stmt.execute(params![
                    diff.source,
                    diff.snapshot_id,
                    diff.namespace,
                    diff.hash,
                    diff.kind.as_str(),
                    diff.old_name,
                    diff.new_name,
                    diff.old_signature,
                    diff.new_signature,
                    diff.detected_at.to_rfc3339(),
                ])?;
            }
        }

        tx.commit()?;
        Ok(())
    }

    pub fn list_native_diffs(
        &self,
        namespace: Option<&str>,
        kind: Option<NativeChangeKind>,
        limit: usize,
    ) -> Result<Vec<NativeDiff>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let limit_i64 = limit.clamp(1, 200) as i64;
        let ns_filter = namespace.map(|s| s.to_ascii_uppercase());
        let kind_filter = kind.map(|k| k.as_str().to_string());

        let mut stmt = conn.prepare(
            "SELECT source, snapshot_id, namespace, hash, kind, old_name, new_name, old_signature, new_signature, detected_at
             FROM native_diffs
             WHERE (?1 IS NULL OR UPPER(namespace) = ?1)
               AND (?2 IS NULL OR kind = ?2)
             ORDER BY detected_at DESC, id DESC
             LIMIT ?3",
        )?;

        let iter = stmt.query_map(params![ns_filter, kind_filter, limit_i64], |row| {
            let kind_str: String = row.get(4)?;
            let detected_str: String = row.get(9)?;
            Ok(NativeDiff {
                source: row.get(0)?,
                snapshot_id: row.get(1)?,
                namespace: row.get(2)?,
                hash: row.get(3)?,
                kind: NativeChangeKind::from_str_lossy(&kind_str),
                old_name: row.get(5)?,
                new_name: row.get(6)?,
                old_signature: row.get(7)?,
                new_signature: row.get(8)?,
                detected_at: parse_dt(&detected_str),
            })
        })?;

        let mut out = Vec::new();
        for item in iter {
            out.push(item?);
        }
        Ok(out)
    }

    pub fn search_natives(&self, query: &str, limit: usize) -> Result<Vec<NativeEntry>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let pattern = format!("%{}%", query.trim().to_ascii_uppercase());
        let limit_i64 = limit.clamp(1, 100) as i64;

        let mut stmt = conn.prepare(
            "SELECT entry_json
             FROM native_entries
             WHERE UPPER(name) LIKE ?1 OR UPPER(hash) LIKE ?1 OR UPPER(namespace) LIKE ?1
             ORDER BY name ASC
             LIMIT ?2",
        )?;
        let iter = stmt.query_map(params![pattern, limit_i64], |row| row.get::<_, String>(0))?;

        let mut out = Vec::new();
        for json in iter {
            let entry: NativeEntry = serde_json::from_str(&json?)?;
            out.push(entry);
        }
        Ok(out)
    }

    pub fn total_indexed_natives(&self) -> Result<u64> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let count: i64 = conn.query_row("SELECT COUNT(*) FROM native_entries", [], |r| r.get(0))?;
        Ok(count.max(0) as u64)
    }

    pub fn get_native_entry(&self, namespace: &str, hash: &str) -> Result<Option<NativeEntry>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let ns = namespace.trim().to_ascii_uppercase();
        let h = hash.trim().to_ascii_uppercase();
        let row: Option<String> = conn
            .query_row(
                "SELECT entry_json
                 FROM native_entries
                 WHERE UPPER(namespace) = ?1 AND UPPER(hash) = ?2
                 LIMIT 1",
                params![ns, h],
                |r| r.get(0),
            )
            .optional()?;
        match row {
            Some(json) => Ok(Some(serde_json::from_str(&json)?)),
            None => Ok(None),
        }
    }

    pub fn list_native_diffs_for_hash(
        &self,
        namespace: &str,
        hash: &str,
        limit: usize,
    ) -> Result<Vec<NativeDiff>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let ns = namespace.trim().to_ascii_uppercase();
        let h = hash.trim().to_ascii_uppercase();
        let limit_i64 = limit.clamp(1, 50) as i64;
        let mut stmt = conn.prepare(
            "SELECT source, snapshot_id, namespace, hash, kind, old_name, new_name, old_signature, new_signature, detected_at
             FROM native_diffs
             WHERE UPPER(namespace) = ?1 AND UPPER(hash) = ?2
             ORDER BY detected_at DESC, id DESC
             LIMIT ?3",
        )?;
        let iter = stmt.query_map(params![ns, h, limit_i64], |row| {
            let kind_str: String = row.get(4)?;
            let detected_str: String = row.get(9)?;
            Ok(NativeDiff {
                source: row.get(0)?,
                snapshot_id: row.get(1)?,
                namespace: row.get(2)?,
                hash: row.get(3)?,
                kind: NativeChangeKind::from_str_lossy(&kind_str),
                old_name: row.get(5)?,
                new_name: row.get(6)?,
                old_signature: row.get(7)?,
                new_signature: row.get(8)?,
                detected_at: parse_dt(&detected_str),
            })
        })?;
        let mut out = Vec::new();
        for item in iter {
            out.push(item?);
        }
        Ok(out)
    }

    pub fn list_natives_in_namespace(
        &self,
        namespace: &str,
        exclude_hash: &str,
        limit: usize,
    ) -> Result<Vec<NativeEntry>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let ns = namespace.trim().to_ascii_uppercase();
        let ex = exclude_hash.trim().to_ascii_uppercase();
        let limit_i64 = limit.clamp(1, 50) as i64;
        let mut stmt = conn.prepare(
            "SELECT entry_json
             FROM native_entries
             WHERE UPPER(namespace) = ?1 AND UPPER(hash) != ?2
             ORDER BY name ASC
             LIMIT ?3",
        )?;
        let iter = stmt.query_map(params![ns, ex, limit_i64], |row| row.get::<_, String>(0))?;
        let mut out = Vec::new();
        for json in iter {
            out.push(serde_json::from_str(&json?)?);
        }
        Ok(out)
    }

    pub fn list_native_index(&self, limit: usize) -> Result<Vec<(String, String, String)>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let limit_i64 = limit.clamp(1, 10000) as i64;
        let mut stmt = conn.prepare(
            "SELECT namespace, hash, name
             FROM native_entries
             ORDER BY CASE WHEN source = 'cfx' THEN 0 ELSE 1 END, namespace ASC, name ASC
             LIMIT ?1",
        )?;
        let iter = stmt.query_map(params![limit_i64], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })?;
        let mut out = Vec::new();
        for item in iter {
            out.push(item?);
        }
        Ok(out)
    }

    pub fn list_artifacts_by_build(&self, build: &str) -> Result<Vec<ArtifactRecord>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut stmt = conn.prepare(
            "SELECT id, platform, channel, build, os, download_url, txadmin_version, commit_sha, summary, discovered_at
             FROM artifacts
             WHERE build = ?1
             ORDER BY discovered_at DESC",
        )?;
        let iter = stmt.query_map(params![build.trim()], |row| {
            let platform_str: String = row.get(1)?;
            let discovered_str: String = row.get(9)?;
            Ok(ArtifactRecord {
                id: row.get(0)?,
                platform: Platform::from_str_lossy(&platform_str),
                channel: row.get(2)?,
                build: row.get(3)?,
                os: row.get(4)?,
                download_url: row.get(5)?,
                txadmin_version: row.get(6)?,
                commit_sha: row.get(7)?,
                summary: row.get(8)?,
                discovered_at: parse_dt(&discovered_str),
            })
        })?;
        let mut out = Vec::new();
        for item in iter {
            out.push(item?);
        }
        Ok(out)
    }

    pub fn insert_announcement_if_new(&self, item: &ForumAnnouncement) -> Result<bool> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let rows = conn.execute(
            "INSERT OR IGNORE INTO announcements
             (topic_id, title, slug, url, category, tags_json, relevance_score, matched_keywords_json, created_at, discovered_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                item.topic_id,
                item.title,
                item.slug,
                item.url,
                item.category,
                serde_json::to_string(&item.tags)?,
                i64::from(item.relevance_score),
                serde_json::to_string(&item.matched_keywords)?,
                item.created_at.to_rfc3339(),
                item.discovered_at.to_rfc3339(),
            ],
        )?;
        Ok(rows > 0)
    }

    pub fn list_announcements(
        &self,
        min_relevance: u32,
        limit: usize,
    ) -> Result<Vec<ForumAnnouncement>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let limit_i64 = limit.clamp(1, 200) as i64;
        let mut stmt = conn.prepare(
            "SELECT topic_id, title, slug, url, category, tags_json, relevance_score, matched_keywords_json, created_at, discovered_at
             FROM announcements
             WHERE relevance_score >= ?1
             ORDER BY created_at DESC
             LIMIT ?2",
        )?;

        let iter = stmt.query_map(params![i64::from(min_relevance), limit_i64], |row| {
            let tags_json: String = row.get(5)?;
            let kw_json: String = row.get(7)?;
            let created_str: String = row.get(8)?;
            let discovered_str: String = row.get(9)?;
            Ok(ForumAnnouncement {
                topic_id: row.get(0)?,
                title: row.get(1)?,
                slug: row.get(2)?,
                url: row.get(3)?,
                category: row.get(4)?,
                tags: serde_json::from_str(&tags_json).unwrap_or_default(),
                relevance_score: row.get::<_, i64>(6)?.max(0) as u32,
                matched_keywords: serde_json::from_str(&kw_json).unwrap_or_default(),
                created_at: parse_dt(&created_str),
                discovered_at: parse_dt(&discovered_str),
            })
        })?;

        let mut out = Vec::new();
        for item in iter {
            out.push(item?);
        }
        Ok(out)
    }

    pub fn insert_ecosystem_snapshot(&self, snap: &EcosystemSnapshot) -> Result<()> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        conn.execute(
            "INSERT INTO ecosystem_snapshots
             (captured_at, total_servers, total_players, fr_servers, fr_players,
              by_platform_servers_json, by_platform_players_json,
              fr_by_platform_servers_json, fr_by_platform_players_json,
              top_builds_json, top_tags_json, top_resources_json, decode_errors)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                snap.captured_at.to_rfc3339(),
                snap.total_servers as i64,
                snap.total_players as i64,
                snap.fr_servers as i64,
                snap.fr_players as i64,
                serde_json::to_string(&snap.by_platform_servers)?,
                serde_json::to_string(&snap.by_platform_players)?,
                serde_json::to_string(&snap.fr_by_platform_servers)?,
                serde_json::to_string(&snap.fr_by_platform_players)?,
                serde_json::to_string(&snap.top_builds)?,
                serde_json::to_string(&snap.top_tags)?,
                serde_json::to_string(&snap.top_resources)?,
                snap.decode_errors as i64,
            ],
        )?;
        Ok(())
    }

    pub fn latest_ecosystem_snapshot(&self) -> Result<Option<EcosystemSnapshot>> {
        let mut list = self.list_ecosystem_history(1)?;
        Ok(list.pop())
    }

    pub fn list_ecosystem_history(&self, limit: usize) -> Result<Vec<EcosystemSnapshot>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let limit_i64 = limit.clamp(1, 500) as i64;
        let mut stmt = conn.prepare(
            "SELECT captured_at, total_servers, total_players, fr_servers, fr_players,
                    by_platform_servers_json, by_platform_players_json,
                    fr_by_platform_servers_json, fr_by_platform_players_json,
                    top_builds_json, top_tags_json, top_resources_json, decode_errors
             FROM ecosystem_snapshots
             ORDER BY captured_at DESC
             LIMIT ?1",
        )?;

        let iter = stmt.query_map(params![limit_i64], |row| {
            let captured_str: String = row.get(0)?;
            let bps: String = row.get(5)?;
            let bpp: String = row.get(6)?;
            let fbps: String = row.get(7)?;
            let fbpp: String = row.get(8)?;
            let builds: String = row.get(9)?;
            let tags: String = row.get(10)?;
            let resources: String = row.get(11)?;

            Ok(EcosystemSnapshot {
                captured_at: parse_dt(&captured_str),
                total_servers: row.get::<_, i64>(1)?.max(0) as u64,
                total_players: row.get::<_, i64>(2)?.max(0) as u64,
                fr_servers: row.get::<_, i64>(3)?.max(0) as u64,
                fr_players: row.get::<_, i64>(4)?.max(0) as u64,
                by_platform_servers: serde_json::from_str::<BTreeMap<String, u64>>(&bps)
                    .unwrap_or_default(),
                by_platform_players: serde_json::from_str::<BTreeMap<String, u64>>(&bpp)
                    .unwrap_or_default(),
                fr_by_platform_servers: serde_json::from_str::<BTreeMap<String, u64>>(&fbps)
                    .unwrap_or_default(),
                fr_by_platform_players: serde_json::from_str::<BTreeMap<String, u64>>(&fbpp)
                    .unwrap_or_default(),
                top_builds: serde_json::from_str::<Vec<RankedCount>>(&builds).unwrap_or_default(),
                top_tags: serde_json::from_str::<Vec<RankedCount>>(&tags).unwrap_or_default(),
                top_resources: serde_json::from_str::<Vec<RankedCount>>(&resources)
                    .unwrap_or_default(),
                decode_errors: row.get::<_, i64>(12)?.max(0) as u64,
            })
        })?;

        let mut out = Vec::new();
        for item in iter {
            out.push(item?);
        }
        Ok(out)
    }

    pub fn insert_agent_telemetry(&self, report: &AgentTelemetryReport) -> Result<()> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        conn.execute(
            "INSERT INTO agent_telemetry
             (agent_id, platform, server_build, players_online, tick_rate_hz, tick_p95_ms,
              cpu_percent, memory_mb, uptime_secs, crashes_24h, reported_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                report.agent_id,
                report.platform.as_str(),
                report.server_build,
                i64::from(report.players_online),
                report.tick_rate_hz.map(f64::from),
                report.tick_p95_ms.map(f64::from),
                report.cpu_percent.map(f64::from),
                report.memory_mb.map(|v| v as i64),
                report.uptime_secs as i64,
                i64::from(report.crashes_24h),
                report.reported_at.to_rfc3339(),
            ],
        )?;
        Ok(())
    }

    pub fn build_stability_summaries(&self, limit: usize) -> Result<Vec<BuildStabilitySummary>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let limit_i64 = limit.clamp(1, 100) as i64;
        let mut stmt = conn.prepare(
            "SELECT platform,
                    server_build,
                    COUNT(DISTINCT agent_id) AS reporting_agents,
                    COUNT(*) AS total_reports,
                    AVG(tick_p95_ms) AS avg_tick_p95_ms,
                    AVG(cpu_percent) AS avg_cpu_percent,
                    SUM(crashes_24h) AS total_crashes_24h,
                    MAX(reported_at) AS last_seen_at
             FROM agent_telemetry
             GROUP BY platform, server_build
             ORDER BY last_seen_at DESC
             LIMIT ?1",
        )?;

        let iter = stmt.query_map(params![limit_i64], |row| {
            let platform_str: String = row.get(0)?;
            let reporting_agents = row.get::<_, i64>(2)?.max(0) as u64;
            let total_reports = row.get::<_, i64>(3)?.max(1) as u64;
            let avg_tick_p95_ms: Option<f64> = row.get(4)?;
            let avg_cpu_percent: Option<f64> = row.get(5)?;
            let total_crashes_24h = row.get::<_, i64>(6)?.max(0) as u64;
            let last_seen_str: String = row.get(7)?;

            let crash_penalty = ((total_crashes_24h as f64) / (total_reports as f64)) * 35.0;
            let tick_penalty = avg_tick_p95_ms
                .map(|ms| (ms - 16.67).max(0.0) * 1.5)
                .unwrap_or(0.0);
            let stability_score = (100.0 - crash_penalty - tick_penalty).clamp(0.0, 100.0);

            Ok(BuildStabilitySummary {
                platform: Platform::from_str_lossy(&platform_str),
                server_build: row.get(1)?,
                reporting_agents,
                total_reports,
                avg_tick_p95_ms,
                avg_cpu_percent,
                total_crashes_24h,
                stability_score: (stability_score * 10.0).round() / 10.0,
                last_seen_at: parse_dt(&last_seen_str),
            })
        })?;

        let mut out = Vec::new();
        for item in iter {
            out.push(item?);
        }
        Ok(out)
    }

    pub fn record_collector_run(
        &self,
        name: &str,
        ok: bool,
        items_processed: u64,
        error: Option<&str>,
    ) -> Result<()> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let now = Utc::now().to_rfc3339();
        if ok {
            conn.execute(
                "INSERT INTO collector_runs (name, last_run_at, last_success_at, last_error, items_processed)
                 VALUES (?1, ?2, ?2, NULL, ?3)
                 ON CONFLICT(name) DO UPDATE SET
                     last_run_at = excluded.last_run_at,
                     last_success_at = excluded.last_success_at,
                     last_error = NULL,
                     items_processed = excluded.items_processed",
                params![name, now, items_processed as i64],
            )?;
        } else {
            conn.execute(
                "INSERT INTO collector_runs (name, last_run_at, last_success_at, last_error, items_processed)
                 VALUES (?1, ?2, NULL, ?3, ?4)
                 ON CONFLICT(name) DO UPDATE SET
                     last_run_at = excluded.last_run_at,
                     last_error = excluded.last_error,
                     items_processed = excluded.items_processed",
                params![name, now, error, items_processed as i64],
            )?;
        }
        Ok(())
    }

    pub fn list_collector_statuses(&self) -> Result<Vec<CollectorStatus>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut stmt = conn.prepare(
            "SELECT name, last_run_at, last_success_at, last_error, items_processed
             FROM collector_runs
             ORDER BY name ASC",
        )?;
        let iter = stmt.query_map([], |row| {
            let last_run_str: String = row.get(1)?;
            let last_success_str: Option<String> = row.get(2)?;
            Ok(CollectorStatus {
                name: row.get(0)?,
                last_run_at: parse_dt(&last_run_str),
                last_success_at: last_success_str.as_deref().map(parse_dt),
                last_error: row.get(3)?,
                items_processed: row.get::<_, i64>(4)?.max(0) as u64,
            })
        })?;
        let mut out = Vec::new();
        for item in iter {
            out.push(item?);
        }
        Ok(out)
    }

    pub fn prune_old_records(
        &self,
        ecosystem_keep_days: i64,
        telemetry_keep_days: i64,
    ) -> Result<(usize, usize)> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let eco_cutoff =
            (Utc::now() - chrono::Duration::days(ecosystem_keep_days.max(1))).to_rfc3339();
        let tel_cutoff =
            (Utc::now() - chrono::Duration::days(telemetry_keep_days.max(1))).to_rfc3339();
        let eco_deleted = conn.execute(
            "DELETE FROM ecosystem_snapshots WHERE captured_at < ?1",
            params![eco_cutoff],
        )?;
        let tel_deleted = conn.execute(
            "DELETE FROM agent_telemetry WHERE reported_at < ?1",
            params![tel_cutoff],
        )?;
        Ok((eco_deleted, tel_deleted))
    }
}

fn parse_dt(raw: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(raw)
        .map(|dt| dt.with_timezone(&Utc))
        .unwrap_or_else(|_| Utc::now())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rageops_core::{NativeEntry, NativeParam};

    #[test]
    fn stores_and_queries_artifacts_natives_and_stability() {
        let db = Database::open_in_memory().unwrap();
        let now = Utc::now();

        let art = ArtifactRecord {
            id: "fivem-enhanced:linux:latest:b170".into(),
            platform: Platform::FivemEnhanced,
            channel: "latest".into(),
            build: "b170".into(),
            os: "linux".into(),
            download_url: Some("https://example.invalid/b170.tar.xz".into()),
            txadmin_version: None,
            commit_sha: None,
            summary: Some("Enhanced build b170".into()),
            discovered_at: now,
        };
        assert!(db.insert_artifact_if_new(&art).unwrap());
        assert!(!db.insert_artifact_if_new(&art).unwrap());
        assert_eq!(
            db.list_artifacts(Some(Platform::FivemEnhanced), 10)
                .unwrap()
                .len(),
            1
        );

        let mut catalog = NativeCatalog::new();
        catalog.insert(
            "CFX::0X1".into(),
            NativeEntry {
                namespace: "CFX".into(),
                hash: "0X1".into(),
                name: "GET_PLAYERS".into(),
                params: vec![NativeParam {
                    name: "source".into(),
                    param_type: "int".into(),
                }],
                return_type: "object".into(),
                api_set: Some("server".into()),
                description: None,
            },
        );
        db.save_native_snapshot_and_diffs("cfx", "snap-1", &catalog, &[], now)
            .unwrap();
        assert_eq!(db.total_indexed_natives().unwrap(), 1);
        assert_eq!(db.search_natives("players", 10).unwrap().len(), 1);

        db.insert_agent_telemetry(&AgentTelemetryReport {
            agent_id: "node-fr-1".into(),
            platform: Platform::FivemEnhanced,
            server_build: "b170".into(),
            players_online: 14,
            tick_rate_hz: Some(60.0),
            tick_p95_ms: Some(12.4),
            cpu_percent: Some(18.5),
            memory_mb: Some(920),
            uptime_secs: 86400,
            crashes_24h: 0,
            reported_at: now,
        })
        .unwrap();

        let stability = db.build_stability_summaries(10).unwrap();
        assert_eq!(stability.len(), 1);
        assert_eq!(stability[0].stability_score, 100.0);
    }
}
