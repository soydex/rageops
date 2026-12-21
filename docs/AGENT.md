# rageops-agent

Lightweight Rust Linux companion daemon for `cfx-server` (FiveM Enhanced), `FXServer` (FiveM Legacy / RedM), and future SixM servers.

## Capabilities

- **Unix Domain Socket HTTP + SSE API** (`/run/rageops-agent.sock`) for local panels and Docker dashboards without exposing privileged ports on TCP.
- **Graceful `systemd` lifecycle control**: executes an optional pre-stop RCON command (e.g. kicking players cleanly) before `systemctl stop` or `systemctl restart`.
- **Async UDP RCON**: non-blocking UDP RCON bridge with Cfx color stripping and strict payload validation.
- **Live log streaming**: `GET /logs?n=150` snapshot and `GET /logs/stream` SSE live tail via `journalctl -f`.
- **Atomic artifact management & auto-rollback**: installs or switches versioned server builds via atomic symlink swap (`rename(2)`), verifies `/dynamic.json` health after restart, and automatically rolls back to the previous build if healthcheck fails.
- **Radar integration (opt-in)**: checks `rageops-radar` for newer platform builds and optionally pushes anonymized build stability metrics (`POST /api/v1/agent/telemetry`).

## Endpoints (Unix Socket)

| Method | Path | Description |
| --- | --- | --- |
| `GET` | `/health` | Agent health and uptime |
| `GET` | `/status` | Service state, PID, uptime, RSS memory, active build, players, update flag |
| `GET` | `/logs?n=150` | Last `N` lines from `journalctl` (`10..500`) |
| `GET` | `/logs/stream?n=40` | Real-time SSE log stream (`event: log`) |
| `POST` | `/control/{action}` | `start`, `stop`, or `restart` with graceful pre-stop RCON |
| `POST` | `/command` | Execute an RCON command (`{"command": "status"}`) |
| `GET` | `/artifacts` | Installed builds, active symlink, rollback target, latest Radar build |
| `POST` | `/artifacts/switch` | Atomic symlink switch + optional restart & auto-rollback |
| `POST` | `/artifacts/install` | HTTPS download, staging extraction, atomic switch & auto-rollback |
| `POST` | `/artifacts/rollback` | Instant rollback to `.rageops-previous` build |
| `GET` | `/metrics` | Latest `AgentTelemetryReport` JSON |

## Quick Install (Ubuntu / Debian)

```bash
cargo build --release --bin rageops-agent
sudo install -m 0755 target/release/rageops-agent /usr/local/bin/rageops-agent
sudo mkdir -p /etc/rageops
sudo cp deploy/agent.example.toml /etc/rageops/agent.toml
sudo cp deploy/systemd/rageops-agent.service /etc/systemd/system/rageops-agent.service
sudo systemctl daemon-reload
sudo systemctl enable --now rageops-agent
```

Test over Unix socket:

```bash
curl -s --unix-socket /run/rageops-agent.sock http://localhost/status | jq
curl -s --unix-socket /run/rageops-agent.sock http://localhost/artifacts | jq
```
