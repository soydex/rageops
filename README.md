# rageops

[Version française](README.fr.md)

Open-source Rust observability, release radar, and server operations toolkit for the **RAGE / Cfx.re ecosystem** — built for **FiveM Legacy**, **FiveM for GTA V Enhanced (`cfx-server`)**, **RedM**, and ready for **GTA VI / SixM** from day one.

---

## Why rageops

The Cfx.re stack is moving from legacy `FXServer` to next-gen `cfx-server` (60–120 Hz OneSync, .NET 10, Cfx Portal, Gen9 Enhanced) and laying the groundwork for future RAGE titles. Server owners and developers lack a fast, lightweight, open-source Rust stack that:

1. **Tracks platform changes in real time (`rageops-radar`)** — server artifacts, CitizenFX commits, native signature diffs, official forum announcements, and live master-list adoption (Legacy vs Enhanced, FR vs Global).
2. **Operates Linux game servers cleanly (`rageops-agent`)** — async UDP RCON, atomic symlink artifact upgrades with rollback, tick profiling, and opt-in anonymized build stability telemetry back to the radar.

---

## Workspace Structure

```text
rageops/
├── Cargo.toml
├── crates/
│   ├── rageops-core/      # Shared models, platform classifier, native diff engine, zero-dep Protobuf decoder
│   ├── rageops-radar/     # 24/7 ingestion daemon, SQLite WAL store, Axum REST + SSE API, Discord webhooks
│   └── rageops-agent/     # Lightweight Linux server companion (async UDP RCON, config & symlink tooling)
├── web/                   # Public dark UI (Next.js 16 + Bun + Tailwind v4) with live SSE & FR/EN switch
├── docs/
│   ├── ARCHITECTURE.md
│   └── ARCHITECTURE.fr.md
├── Dockerfile
└── docker-compose.yml
```

---

## Phase 1 Features (`rageops-radar`)

- **Artifacts & Commit Tracker**: Polls Cfx.re Linux/Win32 changelog feeds and `citizenfx/fivem` commits, flagging Enhanced / Gen9 / `cfx-server` / SixM signals.
- **Native Catalog Diff Engine**: Parses `natives_cfx.json` and `natives.json`, stores indexed entries in SQLite WAL, and records `added`, `removed`, `renamed`, and `signature_changed` diffs.
- **Cfx.re Announcements Radar**: Scores Discourse forum feeds (`forum.cfx.re`) against weighted RAGE / Enhanced / SixM keywords.
- **Protobuf Master-List Decoder**: Zero-dependency Rust wire decoder for `frontend.cfx-services.net/api/servers/streamRedir/`, aggregating server/player counts by platform (`fivem-legacy`, `fivem-enhanced`, `redm`, `sixm`) and French vs Global distribution.
- **Build Stability Index**: Authenticated `POST /api/v1/agent/telemetry` endpoint aggregating opt-in `rageops-agent` metrics (p95 tick time, CPU, 24 h crashes) into a per-build stability score.
- **Live Streaming & Alerts**: Axum REST API, Server-Sent Events (`/api/v1/events`), and Discord webhook embeds.

---

## API Endpoints

| Method | Path | Description |
| --- | --- | --- |
| `GET` | `/health` | Service status and uptime |
| `GET` | `/api/v1/overview` | Combined snapshot for dashboards |
| `GET` | `/api/v1/artifacts?platform=&limit=` | Tracked server artifacts and notable commits |
| `GET` | `/api/v1/natives/diffs?namespace=&kind=&limit=` | Historical native catalog diffs |
| `GET` | `/api/v1/natives/search?q=&limit=` | Search indexed Cfx / GTA V natives |
| `GET` | `/api/v1/announcements?min_relevance=&limit=` | Scored Cfx.re announcements |
| `GET` | `/api/v1/ecosystem/latest` | Latest decoded master-list metrics (Global + FR) |
| `GET` | `/api/v1/ecosystem/history?limit=` | Time-series ecosystem adoption snapshots |
| `GET` | `/api/v1/stability?limit=` | Community build stability scores |
| `GET` | `/api/v1/collectors` | Collector execution health |
| `GET` | `/api/v1/feed.xml` | Atom 1.0 feed (builds, native diffs, announcements) |
| `POST` | `/api/v1/agent/telemetry` | Opt-in build telemetry ingestion (fail-closed, requires `Bearer <RAGEOPS_AGENT_TOKEN>`) |
| `GET` | `/api/v1/events` | Real-time Server-Sent Events (`event: radar`) |

---

## Quick Start

```bash
cp .env.example .env
cargo test --workspace

cargo run --bin rageops-radar -- poll-once --collector artifacts
cargo run --bin rageops-radar -- serve
```

Offline native catalog diff:

```bash
cargo run --bin rageops-radar -- diff-natives old_natives.json new_natives.json --source cfx
```

Agent CLI (Phase 2 preview):

```bash
cargo run --bin rageops-agent -- init-config
cargo run --bin rageops-agent -- rcon "status" --addr 127.0.0.1:30120 --password "$RCON_PASSWORD"
```

---

## VPS Deployment (Docker)

`docker-compose.yml` binds strictly to `172.17.0.1:8080` (Nginx Proxy Manager bridge) and `127.0.0.1:8080` — never `0.0.0.0` — and runs as non-root (`1000:1000`) with a read-only root filesystem and `cap_drop: [ALL]`.

```bash
cp .env.example .env
mkdir -p /home/ubuntu/rageops-data
docker compose up -d --build
```

---

## Roadmap

- **Phase 1 (Done)**: `rageops-radar` ingestion, SQLite WAL storage, REST + SSE API, Discord webhooks, Docker hardening.
- **Phase 1b (Done)**: Public dark web UI (`web/`, Next.js 16 + Tailwind v4) with Global/FR adoption split, live native search, SSE updates, and bilingual FR/EN toggle.
- **Phase 2 (Done)**: Full `rageops-agent` Linux daemon (Unix socket HTTP/SSE API, `systemd` lifecycle with graceful pre-stop RCON, atomic `cfx-server` artifact install/switch/auto-rollback, `/proc` metrics, opt-in Radar stability telemetry — see [docs/AGENT.md](docs/AGENT.md)).
- **Phase 3**: Native SixM / GTA VI provider plug-in on day one of Cfx.re / Rockstar PC server tools.

---

## Disclaimer & License

Independent open-source project — **not affiliated with Rockstar Games, Take-Two Interactive, or Cfx.re**. All trademarks belong to their respective owners.

MIT — see [LICENSE](LICENSE). Production deployment details in [docs/DEPLOY.md](docs/DEPLOY.md).
