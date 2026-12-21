export type Locale = "fr" | "en";

export const COPY = {
  fr: {
    subtitle: "Observatoire temps réel RAGE · Cfx.re · FiveM Enhanced · SixM",
    live: "En direct",
    reconnecting: "Synchronisation…",
    offline: "API hors ligne",
    offlineTitle: "Backend rageops-radar indisponible",
    offlineDesc:
      "Lancez rageops-radar serve ou vérifiez RAGEOPS_API_URL pour alimenter l'observatoire en temps réel.",
    navOverview: "Écosystème",
    navBuilds: "Builds",
    navNatives: "Natives",
    navAnnouncements: "Annonces",
    scopeGlobal: "Monde",
    scopeFr: "France",
    servers: "serveurs actifs",
    players: "joueurs en ligne",
    frShare: "part FR",
    decodeErrors: "erreurs Protobuf",
    sixmWatch: "Canal SixM / GTA VI",
    sixmStandby:
      "En veille — bascule automatique dès le premier serveur ou build officiel",
    activeBuildsTitle: "Builds & Stabilité",
    activeBuildsDesc:
      "Channels Legacy, Enhanced observés en prod et télémétrie agent",
    enhancedTag: "Enhanced",
    legacyTag: "Legacy",
    sixmTag: "SixM",
    redmTag: "RedM",
    allTag: "Tous",
    stabilityTitle: "Indice de stabilité par build",
    stabilityEmpty:
      "Aucun rapport d'agent reçu. Branchez rageops-agent en opt-in pour mesurer la dérive de tick et les crashs par build.",
    nativesTitle: "Explorateur & Diffs de Natives",
    nativesDesc: "natives Cfx & GTA V indexées en SQLite WAL",
    searchPlaceholder:
      "Rechercher une native, un namespace ou un hash (ex: ROUTING_BUCKET, SET_SYNC, 0x…)",
    searchHint:
      "Touche / pour chercher · clic sur une ligne pour copier la signature",
    copied: "Copié",
    noNativeResults: "Aucune native trouvée pour cette requête.",
    nativeDiffsEmpty:
      "Baseline enregistrée. Les futurs ajouts, renommages et changements de signature apparaîtront ici automatiquement.",
    tabSearch: "Index live",
    tabDiffs: "Diffs récents",
    artifactsTitle: "Flux Builds & Commits CitizenFX",
    artifactsDesc:
      "Artifacts Linux/Win32, builds Enhanced early-access et commits clés",
    announcementsTitle: "Veille Officielle forum.cfx.re",
    announcementsDesc:
      "Annonces Cfx.re et sujets Server Development scorés par pertinence",
    topBuildsTitle: "Top Builds sur la Master-List",
    topTagsTitle: "Tags dominants",
    collectorsTitle: "Collecteurs Rust",
    lastCaptured: "Dernier relevé",
    openSource: "Open Source · MIT",
    historyTitle: "Courbe d'adoption dans le temps",
    historyDesc:
      "Historique des relevés Protobuf sur la master-list Cfx.re (Legacy vs Enhanced)",
    historyServers: "Serveurs",
    historyPlayers: "Joueurs",
    historySinglePoint:
      "Premier relevé enregistré. La courbe se trace automatiquement à chaque cycle du collecteur (15 min).",
    rssFeed: "Flux Atom",
    detailsLink: "Fiche",
    disclaimer:
      "Projet indépendant open-source — non affilié à Rockstar Games, Take-Two Interactive ou Cfx.re.",
  },
  en: {
    subtitle: "Real-time RAGE · Cfx.re · FiveM Enhanced · SixM Observatory",
    live: "Live",
    reconnecting: "Syncing…",
    offline: "API offline",
    offlineTitle: "rageops-radar backend unreachable",
    offlineDesc:
      "Start rageops-radar serve or verify RAGEOPS_API_URL to feed live ecosystem data.",
    navOverview: "Ecosystem",
    navBuilds: "Builds",
    navNatives: "Natives",
    navAnnouncements: "Announcements",
    scopeGlobal: "Global",
    scopeFr: "France",
    servers: "active servers",
    players: "players online",
    frShare: "FR share",
    decodeErrors: "Protobuf errors",
    sixmWatch: "SixM / GTA VI Channel",
    sixmStandby:
      "Standing by — lights up automatically on the first official build or server",
    activeBuildsTitle: "Active Builds & Stability",
    activeBuildsDesc:
      "Legacy channels, live Enhanced builds, and agent telemetry",
    enhancedTag: "Enhanced",
    legacyTag: "Legacy",
    sixmTag: "SixM",
    redmTag: "RedM",
    allTag: "All",
    stabilityTitle: "Community Build Stability",
    stabilityEmpty:
      "No agent telemetry yet. Connect rageops-agent (opt-in) to track p95 tick latency and 24h crashes per build.",
    nativesTitle: "Native Explorer & Diffs",
    nativesDesc: "indexed Cfx & GTA V natives in SQLite WAL",
    searchPlaceholder:
      "Search a native name, namespace, or hash (e.g. ROUTING_BUCKET, SET_SYNC, 0x…)",
    searchHint: "Press / to focus · click any row to copy its signature",
    copied: "Copied",
    noNativeResults: "No matching natives found.",
    nativeDiffsEmpty:
      "Baseline recorded. New natives, renames, and signature changes will appear here automatically.",
    tabSearch: "Live index",
    tabDiffs: "Recent diffs",
    artifactsTitle: "Builds & CitizenFX Commits",
    artifactsDesc:
      "Linux/Win32 artifacts, early-access Enhanced builds, and notable commits",
    announcementsTitle: "Official forum.cfx.re Radar",
    announcementsDesc:
      "Cfx.re announcements and Server Development threads scored by relevance",
    topBuildsTitle: "Top Master-List Builds",
    topTagsTitle: "Dominant Tags",
    collectorsTitle: "Rust Collectors",
    lastCaptured: "Last captured",
    openSource: "Open Source · MIT",
    historyTitle: "Adoption Over Time",
    historyDesc:
      "Historical Protobuf snapshots from the Cfx.re master list (Legacy vs Enhanced)",
    historyServers: "Servers",
    historyPlayers: "Players",
    historySinglePoint:
      "First snapshot captured. Trend lines populate automatically on every 15-minute collector tick.",
    rssFeed: "Atom Feed",
    detailsLink: "Details",
    disclaimer:
      "Independent open-source project — not affiliated with Rockstar Games, Take-Two Interactive, or Cfx.re.",
  },
} as const;
