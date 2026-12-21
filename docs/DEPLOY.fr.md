# Guide de Déploiement Production (VPS + Nginx Proxy Manager)

## 1. Variables d'environnement (`.env`)

Créer `/home/ubuntu/rageops/.env` depuis `.env.example` et renseigner :

```env
RAGEOPS_PUBLIC_URL=https://radar.soydex.dev
RAGEOPS_AGENT_TOKEN=<openssl rand -hex 32>
RAGEOPS_GITHUB_TOKEN=<PAT GitHub lecture seule sans scope>
RAGEOPS_DISCORD_WEBHOOK_URL=<webhook Discord optionnel>
RAGEOPS_CORS_ORIGINS=https://radar.soydex.dev
```

- `RAGEOPS_AGENT_TOKEN` est **obligatoire** pour activer `POST /api/v1/agent/telemetry` (mode fail-closed : répond `503` si vide).
- `RAGEOPS_GITHUB_TOKEN` fait passer le quota GitHub de 60 à 5 000 req/h.

## 2. Démarrage Docker Compose

Seul `web` est exposé sur le bridge Docker (`172.17.0.1:3010`) ; `radar` reste uniquement sur `127.0.0.1:8080` et dialogue avec `web` sur le réseau interne Compose (`http://radar:8080`).

```bash
mkdir -p /home/ubuntu/rageops-data
docker compose pull && docker compose up -d
```

Ou en build local sur le VPS :

```bash
docker compose up -d --build
```

## 3. Nginx Proxy Manager (NPM)

1. Créer l'enregistrement DNS `A` / `AAAA` (`radar.soydex.dev`) vers le VPS.
2. Ajouter un Proxy Host dans NPM :
   - **Forward Hostname / IP** : `172.17.0.1`
   - **Forward Port** : `3010`
   - **Block Common Exploits** : activé
   - **SSL** : certificat Let's Encrypt + **Force SSL** + **HTTP/2** + **HSTS**
3. Coller `deploy/npm-advanced.conf` dans **Advanced → Custom Nginx Configuration** afin que `/api/events` (SSE) désactive le buffering NGINX.

## 4. Rétention & Sauvegardes

- `rageops-radar` purge automatiquement les `ecosystem_snapshots` de plus de 90 jours et les `agent_telemetry` de plus de 30 jours.
- Sauvegarder `/home/ubuntu/rageops-data/rageops.db` via `.backup` SQLite (déjà ajouté dans `vps/backup/vps-backup.sh`).
