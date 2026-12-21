# rageops

[English version](README.md)

Outillage open-source en **Rust** d'observabilité, de veille technique et d'exploitation serveur pour l'écosystème **RAGE / Cfx.re** — conçu pour **FiveM Legacy**, **FiveM for GTA V Enhanced (`cfx-server`)**, **RedM**, et prêt pour **GTA VI / SixM** dès le premier jour.

---

## Pourquoi rageops

L'écosystème Cfx.re bascule progressivement de l'historique `FXServer` vers la nouvelle génération `cfx-server` (OneSync 60–120 Hz, .NET 10, Cfx Portal, Gen9 Enhanced) qui prépare la suite sur les prochains titres RAGE. Les développeurs et administrateurs manquent d'une stack Rust légère, rapide et open-source capable de :

1. **Suivre l'écosystème en temps réel (`rageops-radar`)** — builds/artifacts serveur, commits CitizenFX, diffs de signatures de natives, annonces officielles du forum Cfx.re et adoption réelle sur la master-list (Legacy vs Enhanced, FR vs Monde).
2. **Piloter proprement les serveurs Linux (`rageops-agent`)** — RCON UDP asynchrone, mise à jour atomique d'artifacts par symlink avec rollback, profiling des ticks et remontée opt-in anonymisée de stabilité par build vers le radar.

---

## Structure du Workspace

```text
rageops/
├── Cargo.toml
├── crates/
│   ├── rageops-core/      # Modèles partagés, classifieur plateforme, moteur de diff natives, décodeur Protobuf sans dépendance
│   ├── rageops-radar/     # Daemon d'ingestion 24/7, stockage SQLite WAL, API Axum REST + SSE, webhooks Discord
│   └── rageops-agent/     # Compagnon serveur Linux léger (RCON UDP async, config & inspection symlink)
├── web/                   # Vitrine web sombre (Next.js 16 + Bun + Tailwind v4) avec SSE live & switch FR/EN
├── docs/
│   ├── ARCHITECTURE.md
│   └── ARCHITECTURE.fr.md
├── Dockerfile
└── docker-compose.yml
```

---

## Fonctionnalités Phase 1 (`rageops-radar`)

- **Suivi Builds & Commits** : interroge les flux officiels Linux/Win32 de Cfx.re ainsi que les commits `citizenfx/fivem`, en détectant automatiquement les signaux Enhanced / Gen9 / `cfx-server` / SixM.
- **Moteur de Diff Natives** : parse `natives_cfx.json` et `natives.json`, maintient un index recherchable en SQLite WAL et journalise chaque changement (`added`, `removed`, `renamed`, `signature_changed`).
- **Veille Forum Cfx.re** : analyse les flux JSON Discourse (`forum.cfx.re`) avec un scoring pondéré sur les mots-clés RAGE / Enhanced / SixM / Project ROME.
- **Décodeur Protobuf Master-List** : décodeur filaire Rust pur (zéro dépendance) pour `frontend.cfx-services.net/api/servers/streamRedir/`, qui agrège serveurs et joueurs par plateforme (`fivem-legacy`, `fivem-enhanced`, `redm`, `sixm`) ainsi que la part francophone (`fr-*`, tags FR).
- **Indice de Stabilité par Build** : endpoint authentifié `POST /api/v1/agent/telemetry` qui agrège les métriques opt-in de `rageops-agent` (tick p95, CPU, crashs 24 h) en un score de stabilité par build.
- **Temps réel & Alertes** : API REST Axum, flux Server-Sent Events (`/api/v1/events`) et embeds Discord.

---

## Endpoints API

| Méthode | Route | Rôle |
| --- | --- | --- |
| `GET` | `/health` | Santé du service et uptime |
| `GET` | `/api/v1/overview` | Vue consolidée pour tableau de bord |
| `GET` | `/api/v1/artifacts?platform=&limit=` | Builds serveur suivis et commits notables |
| `GET` | `/api/v1/natives/diffs?namespace=&kind=&limit=` | Historique des diffs de natives |
| `GET` | `/api/v1/natives/search?q=&limit=` | Recherche dans l'index des natives Cfx / GTA V |
| `GET` | `/api/v1/announcements?min_relevance=&limit=` | Annonces Cfx.re scorées |
| `GET` | `/api/v1/ecosystem/latest` | Dernier snapshot décodé de la master-list (Monde + FR) |
| `GET` | `/api/v1/ecosystem/history?limit=` | Historique d'adoption dans le temps |
| `GET` | `/api/v1/stability?limit=` | Scores communautaires de stabilité par build |
| `GET` | `/api/v1/collectors` | État de santé de chaque collecteur |
| `GET` | `/api/v1/feed.xml` | Flux Atom 1.0 (builds, diffs natives, annonces) |
| `POST` | `/api/v1/agent/telemetry` | Ingestion opt-in de télémétrie agent (fail-closed, exige `Bearer <RAGEOPS_AGENT_TOKEN>`) |
| `GET` | `/api/v1/events` | Flux temps réel Server-Sent Events (`event: radar`) |

---

## Démarrage Rapide

```bash
cp .env.example .env
cargo test --workspace

cargo run --bin rageops-radar -- poll-once --collector artifacts
cargo run --bin rageops-radar -- serve
```

Diff hors-ligne entre deux fichiers de natives :

```bash
cargo run --bin rageops-radar -- diff-natives old_natives.json new_natives.json --source cfx
```

Aperçu CLI Agent (Phase 2) :

```bash
cargo run --bin rageops-agent -- init-config
cargo run --bin rageops-agent -- rcon "status" --addr 127.0.0.1:30120 --password "$RCON_PASSWORD"
```

---

## Déploiement VPS (Docker)

`docker-compose.yml` n'expose jamais de port sur `0.0.0.0` (bind strict sur `172.17.0.1:8080` pour Nginx Proxy Manager et `127.0.0.1:8080` en local), tourne en utilisateur non-root (`1000:1000`), système de fichiers racine en lecture seule et `cap_drop: [ALL]`.

```bash
cp .env.example .env
mkdir -p /home/ubuntu/rageops-data
docker compose up -d --build
```

---

## Feuille de Route

- **Phase 1 (Terminée)** : `rageops-radar` complet (collecteurs, SQLite WAL, API REST + SSE, webhooks Discord, durcissement Docker).
- **Phase 1b (Terminée)** : vitrine web publique sombre (`web/`, Next.js 16 + Tailwind v4) avec vue Monde/FR, recherche de natives, SSE live et bascule FR/EN.
- **Phase 2 (Terminée)** : daemon Linux complet `rageops-agent` (API HTTP/SSE sur socket Unix, cycle de vie `systemd` avec RCON de pré-arrêt, installation/bascule atomique d'artifacts `cfx-server` + rollback auto, métriques `/proc`, télémétrie stabilité opt-in vers le Radar — voir [docs/AGENT.fr.md](docs/AGENT.fr.md)).
- **Phase 3** : ajout du provider `sixm` dès la disponibilité des outils serveur PC GTA VI / Cfx.re.

---

## Avertissement & Licence

Projet indépendant open-source — **non affilié à Rockstar Games, Take-Two Interactive ou Cfx.re**. Toutes les marques citées appartiennent à leurs propriétaires respectifs.

MIT — voir [LICENSE](LICENSE). Guide de mise en production dans [docs/DEPLOY.fr.md](docs/DEPLOY.fr.md).
