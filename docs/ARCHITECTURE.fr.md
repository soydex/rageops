# Architecture

## Objectifs de conception

1. **Efficacité mono-VPS** : empreinte mémoire minimale, une seule base SQLite en mode WAL, aucune file externe ni runtime lourd côté ingestion.
2. **Prêt pour GTA VI / SixM** : chaque table SQLite, route API et classifieur modélise explicitement `Platform` (`fivem-legacy`, `fivem-enhanced`, `redm`, `sixm`). Les champs Protobuf inconnus sont ignorés proprement afin de rester compatible avec les futures évolutions Cfx.re.
3. **Boucle fermée Radar ↔ Agent** : le Radar publie les builds, diffs de natives et indices de stabilité ; `rageops-agent` consomme ces flux pour sécuriser les mises à jour d'artifacts et peut renvoyer en opt-in des métriques anonymisées de stabilité par build.

## Flux de données

```text
  Changelogs Cfx.re ──┐
  GitHub citizenfx  ──┤
  natives(_cfx).json ─┼──▶ rageops-radar (collecteurs Tokio) ──▶ SQLite WAL
  forum.cfx.re JSON ──┤           │                                  │
  streamRedir Proto ──┘           ├──▶ Webhooks Discord              ▼
                                  └──▶ Canal Broadcast ───▶ API Axum REST + SSE
                                                                     ▲
  rageops-agent (hôte Linux) ── télémétrie stabilité opt-in ─────────┘
```

## Décodeur Protobuf (`rageops-core::proto`)

La master-list Cfx.re (`streamRedir`) diffuse des trames préfixées par une taille `u32` little-endian suivie d'un message protobuf `master.Server`. `rageops-core` implémente un décodeur filaire proto3 sans dépendance externe (types `0`, `1`, `2`, `5`), extrayant l'endpoint, les compteurs joueurs, la version serveur, les ressources actives et la map `vars` tout en ignorant les champs inconnus.

## Modèle de sécurité

- `rageops-radar` tourne dans Docker en UID/GID `1000`, `read_only: true`, `cap_drop: [ALL]` et `no-new-privileges:true`.
- Les ports sont liés exclusivement à `172.17.0.1` (bridge Nginx Proxy Manager) et `127.0.0.1` (diagnostic local) afin que les règles iptables de Docker ne contournent jamais UFW.
- `POST /api/v1/agent/telemetry` vérifie `Authorization: Bearer <RAGEOPS_AGENT_TOKEN>` dès que la variable est définie.
