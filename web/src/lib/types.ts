export type Platform =
  | "fivem-legacy"
  | "fivem-enhanced"
  | "redm"
  | "sixm"
  | "unknown";

export type NativeChangeKind =
  | "added"
  | "removed"
  | "renamed"
  | "signature_changed";

export interface ArtifactRecord {
  id: string;
  platform: Platform;
  channel: string;
  build: string;
  os: string;
  download_url: string | null;
  txadmin_version: string | null;
  commit_sha: string | null;
  summary: string | null;
  discovered_at: string;
}

export interface NativeParam {
  name: string;
  type: string;
}

export interface NativeEntry {
  namespace: string;
  hash: string;
  name: string;
  params: NativeParam[];
  return_type: string;
  api_set: string | null;
  description: string | null;
}

export interface NativeDiff {
  source: string;
  snapshot_id: string;
  namespace: string;
  hash: string;
  kind: NativeChangeKind;
  old_name: string | null;
  new_name: string | null;
  old_signature: string | null;
  new_signature: string | null;
  detected_at: string;
}

export interface ForumAnnouncement {
  topic_id: number;
  title: string;
  slug: string;
  url: string;
  category: string;
  tags: string[];
  relevance_score: number;
  matched_keywords: string[];
  created_at: string;
  discovered_at: string;
}

export interface RankedCount {
  key: string;
  count: number;
}

export interface EcosystemSnapshot {
  captured_at: string;
  total_servers: number;
  total_players: number;
  fr_servers: number;
  fr_players: number;
  by_platform_servers: Record<string, number>;
  by_platform_players: Record<string, number>;
  fr_by_platform_servers: Record<string, number>;
  fr_by_platform_players: Record<string, number>;
  top_builds: RankedCount[];
  top_tags: RankedCount[];
  top_resources: RankedCount[];
  decode_errors: number;
}

export interface BuildStabilitySummary {
  platform: Platform;
  server_build: string;
  reporting_agents: number;
  total_reports: number;
  avg_tick_p95_ms: number | null;
  avg_cpu_percent: number | null;
  total_crashes_24h: number;
  stability_score: number;
  last_seen_at: string;
}

export interface CollectorStatus {
  name: string;
  last_run_at: string;
  last_success_at: string | null;
  last_error: string | null;
  items_processed: number;
}

export interface OverviewResponse {
  service: string;
  version: string;
  indexed_natives: number;
  latest_artifacts: ArtifactRecord[];
  latest_native_diffs: NativeDiff[];
  latest_announcements: ForumAnnouncement[];
  ecosystem: EcosystemSnapshot | null;
  stability: BuildStabilitySummary[];
  collectors: CollectorStatus[];
}

export interface NativeDetailResponse {
  entry: NativeEntry;
  diffs: NativeDiff[];
  related: NativeEntry[];
}

export interface NativeIndexItem {
  namespace: string;
  hash: string;
  name: string;
}

export interface BuildDetailResponse {
  build: string;
  records: ArtifactRecord[];
  stability: BuildStabilitySummary[];
  live_server_count: number;
}
