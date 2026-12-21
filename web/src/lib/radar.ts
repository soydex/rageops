import type {
  ArtifactRecord,
  BuildDetailResponse,
  EcosystemSnapshot,
  NativeDetailResponse,
  NativeEntry,
  NativeIndexItem,
  OverviewResponse,
} from "./types";

export function radarBaseUrl(): string {
  return (process.env.RAGEOPS_API_URL || "http://127.0.0.1:8080").replace(
    /\/+$/,
    "",
  );
}

export function publicSiteUrl(): string {
  return (
    process.env.NEXT_PUBLIC_SITE_URL || "https://radar.soydex.dev"
  ).replace(/\/+$/, "");
}

export async function fetchOverview(): Promise<OverviewResponse | null> {
  try {
    const res = await fetch(`${radarBaseUrl()}/api/v1/overview`, {
      cache: "no-store",
      signal: AbortSignal.timeout(5000),
    });
    if (!res.ok) {
      return null;
    }
    return (await res.json()) as OverviewResponse;
  } catch {
    return null;
  }
}

export async function fetchArtifacts(limit = 40): Promise<ArtifactRecord[]> {
  try {
    const res = await fetch(
      `${radarBaseUrl()}/api/v1/artifacts?limit=${limit}`,
      {
        cache: "no-store",
        signal: AbortSignal.timeout(5000),
      },
    );
    if (!res.ok) {
      return [];
    }
    return (await res.json()) as ArtifactRecord[];
  } catch {
    return [];
  }
}

export async function fetchEcosystemHistory(
  limit = 96,
): Promise<EcosystemSnapshot[]> {
  try {
    const res = await fetch(
      `${radarBaseUrl()}/api/v1/ecosystem/history?limit=${limit}`,
      {
        cache: "no-store",
        signal: AbortSignal.timeout(5000),
      },
    );
    if (!res.ok) {
      return [];
    }
    return (await res.json()) as EcosystemSnapshot[];
  } catch {
    return [];
  }
}

export async function searchNatives(
  query: string,
  limit = 30,
): Promise<NativeEntry[]> {
  const res = await fetch(
    `${radarBaseUrl()}/api/v1/natives/search?q=${encodeURIComponent(query)}&limit=${limit}`,
    {
      cache: "no-store",
      signal: AbortSignal.timeout(5000),
    },
  );
  if (!res.ok) {
    return [];
  }
  return (await res.json()) as NativeEntry[];
}

export async function fetchNativeDetail(
  namespace: string,
  hash: string,
): Promise<NativeDetailResponse | null> {
  try {
    const res = await fetch(
      `${radarBaseUrl()}/api/v1/natives/detail?namespace=${encodeURIComponent(namespace)}&hash=${encodeURIComponent(hash)}`,
      {
        cache: "no-store",
        signal: AbortSignal.timeout(5000),
      },
    );
    if (!res.ok) {
      return null;
    }
    return (await res.json()) as NativeDetailResponse;
  } catch {
    return null;
  }
}

let nativeIndexCache: { expiresAt: number; items: NativeIndexItem[] } | null =
  null;

export async function fetchNativeIndex(
  limit = 1500,
): Promise<NativeIndexItem[]> {
  const now = Date.now();
  if (nativeIndexCache && now < nativeIndexCache.expiresAt) {
    return nativeIndexCache.items.slice(0, limit);
  }
  try {
    const res = await fetch(
      `${radarBaseUrl()}/api/v1/natives/index?limit=${limit}`,
      {
        cache: "no-store",
        signal: AbortSignal.timeout(5000),
      },
    );
    if (!res.ok) {
      return [];
    }
    const items = (await res.json()) as NativeIndexItem[];
    nativeIndexCache = { expiresAt: now + 15 * 60 * 1000, items };
    return items;
  } catch {
    return [];
  }
}

export async function fetchBuildDetail(
  build: string,
): Promise<BuildDetailResponse | null> {
  try {
    const res = await fetch(
      `${radarBaseUrl()}/api/v1/builds/detail?build=${encodeURIComponent(build)}`,
      {
        cache: "no-store",
        signal: AbortSignal.timeout(5000),
      },
    );
    if (!res.ok) {
      return null;
    }
    return (await res.json()) as BuildDetailResponse;
  } catch {
    return null;
  }
}
