# Production Deployment Guide (VPS + Nginx Proxy Manager)

## 1. Environment Variables (`.env`)

Create `/home/ubuntu/rageops/.env` from `.env.example` and populate:

```env
RAGEOPS_PUBLIC_URL=https://radar.soydex.dev
RAGEOPS_AGENT_TOKEN=<openssl rand -hex 32>
RAGEOPS_GITHUB_TOKEN=<read-only fine-grained GitHub PAT, no scopes required>
RAGEOPS_DISCORD_WEBHOOK_URL=<optional Discord webhook URL>
RAGEOPS_CORS_ORIGINS=https://radar.soydex.dev
```

- `RAGEOPS_AGENT_TOKEN` is **required** to enable `POST /api/v1/agent/telemetry` (fail-closed: returns `503` when unset).
- `RAGEOPS_GITHUB_TOKEN` raises GitHub API rate limits from 60 req/h to 5,000 req/h.

## 2. Launch with Docker Compose

Only `web` is bound on the Docker bridge (`172.17.0.1:3010`); `radar` stays on `127.0.0.1:8080` and communicates with `web` over the internal Compose network (`http://radar:8080`).

```bash
mkdir -p /home/ubuntu/rageops-data
docker compose pull && docker compose up -d
```

Or build locally on the VPS:

```bash
docker compose up -d --build
```

## 3. Nginx Proxy Manager (NPM)

1. Point your DNS `A` / `AAAA` record (`radar.soydex.dev`) to the VPS IP.
2. Create a Proxy Host in NPM:
   - **Forward Hostname / IP**: `172.17.0.1`
   - **Forward Port**: `3010`
   - **Block Common Exploits**: enabled
   - **SSL**: Let's Encrypt certificate + **Force SSL** + **HTTP/2** + **HSTS**
3. Paste `deploy/npm-advanced.conf` into the **Advanced → Custom Nginx Configuration** box so `/api/events` (SSE) disables proxy buffering cleanly.

## 4. Retention & Backups

- `rageops-radar` automatically prunes `ecosystem_snapshots` older than 90 days and `agent_telemetry` older than 30 days on every ecosystem tick.
- Back up `/home/ubuntu/rageops-data/rageops.db` with SQLite `.backup` (already integrated in `vps/backup/vps-backup.sh`).
