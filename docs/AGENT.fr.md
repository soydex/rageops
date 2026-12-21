# rageops-agent

Daemon compagnon léger en Rust pour les serveurs Linux `cfx-server` (FiveM Enhanced), `FXServer` (FiveM Legacy / RedM) et futurs serveurs SixM.

## Capacités

- **API HTTP + SSE sur socket Unix** (`/run/rageops-agent.sock`) pour piloter le serveur depuis un dashboard Docker sans exposer de port privilégié en TCP.
- **Cycle de vie `systemd` propre** : exécute une commande RCON optionnelle avant arrêt/redémarrage (ex. expulsion propre des joueurs) avant `systemctl stop` / `restart`.
- **RCON UDP asynchrone** : pont UDP non-bloquant avec nettoyage des codes couleur Cfx et validation stricte des commandes.
- **Journaux en direct** : `GET /logs?n=150` en texte brut et `GET /logs/stream` en streaming SSE (`journalctl -f`).
- **Gestion atomique d'artifacts & rollback automatique** : installe ou bascule des builds versionnés par swap atomique de symlink (`rename(2)`), vérifie la santé via `/dynamic.json` après redémarrage, et revient automatiquement au build précédent en cas d'échec.
- **Intégration Radar (opt-in)** : surveille les nouveaux builds sur `rageops-radar` et peut remonter des métriques anonymisées de stabilité par build (`POST /api/v1/agent/telemetry`).

## Endpoints (Socket Unix)

| Méthode | Route | Rôle |
| --- | --- | --- |
| `GET` | `/health` | Santé et uptime de l'agent |
| `GET` | `/status` | État `systemd`, PID, uptime, RAM RSS, build actif, joueurs, mise à jour dispo |
| `GET` | `/logs?n=150` | Dernières `N` lignes `journalctl` (`10..500`) |
| `GET` | `/logs/stream?n=40` | Flux temps réel SSE des logs (`event: log`) |
| `POST` | `/control/{action}` | `start`, `stop` ou `restart` avec RCON de pré-arrêt |
| `POST` | `/command` | Exécution d'une commande RCON (`{"command": "status"}`) |
| `GET` | `/artifacts` | Builds installés, symlink actif, cible de rollback, dernier build Radar |
| `POST` | `/artifacts/switch` | Bascule symlink atomique + restart et rollback auto optionnels |
| `POST` | `/artifacts/install` | Téléchargement HTTPS, extraction en staging, bascule atomique & rollback auto |
| `POST` | `/artifacts/rollback` | Retour immédiat au build `.rageops-previous` |
| `GET` | `/metrics` | Dernier `AgentTelemetryReport` au format JSON |

## Installation rapide (Ubuntu / Debian)

```bash
cargo build --release --bin rageops-agent
sudo install -m 0755 target/release/rageops-agent /usr/local/bin/rageops-agent
sudo mkdir -p /etc/rageops
sudo cp deploy/agent.example.toml /etc/rageops/agent.toml
sudo cp deploy/systemd/rageops-agent.service /etc/systemd/system/rageops-agent.service
sudo systemctl daemon-reload
sudo systemctl enable --now rageops-agent
```

Test sur le socket Unix :

```bash
curl -s --unix-socket /run/rageops-agent.sock http://localhost/status | jq
curl -s --unix-socket /run/rageops-agent.sock http://localhost/artifacts | jq
```
