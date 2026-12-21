# Architecture

## Design Goals

1. **Single-VPS efficiency**: Minimal memory footprint, single SQLite WAL file, zero external brokers or heavy JVM/Node daemons on the ingestion side.
2. **Forward compatibility with GTA VI / SixM**: Every storage table, API route, and classifier models `Platform` explicitly (`fivem-legacy`, `fivem-enhanced`, `redm`, `sixm`). Unknown Protobuf wire tags are safely skipped so future Cfx.re master-list extensions never break ingestion.
3. **Closed feedback loop between Radar and Agent**: The Radar publishes build metadata, native diffs, and stability scores; `rageops-agent` consumes build feeds for safe upgrades and optionally sends back anonymized build stability metrics.

## Data Flow

```text
  Cfx.re Changelogs ──┐
  GitHub citizenfx  ──┤
  natives(_cfx).json ─┼──▶ rageops-radar (Tokio collectors) ──▶ SQLite WAL
  forum.cfx.re JSON ──┤           │                                 │
  streamRedir Proto ──┘           ├──▶ Discord Webhooks             ▼
                                  └──▶ Broadcast Channel ──▶ Axum REST + SSE API
                                                                    ▲
  rageops-agent (Linux host) ── opt-in stability telemetry ─────────┘
```

## Protobuf Wire Decoder (`rageops-core::proto`)

The Cfx.re master list (`streamRedir`) serves length-delimited frames (`u32` little-endian length prefix followed by a `master.Server` protobuf message). `rageops-core` implements a zero-dependency proto3 wire decoder covering wire types `0`, `1`, `2`, and `5`, extracting endpoint, client counts, server version string, active resources, and `vars` map while skipping unknown fields cleanly.

## Security Model

- `rageops-radar` runs in Docker as UID/GID `1000` with `read_only: true`, `cap_drop: [ALL]`, and `no-new-privileges:true`.
- Ports are bound exclusively to `172.17.0.1` (reverse proxy bridge) and `127.0.0.1` (local diagnostics) so Docker iptables rules never bypass UFW.
- `POST /api/v1/agent/telemetry` enforces `Authorization: Bearer <RAGEOPS_AGENT_TOKEN>` whenever configured.
