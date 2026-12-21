import type { MetadataRoute } from "next";
import { fetchArtifacts, fetchNativeIndex, publicSiteUrl } from "@/lib/radar";

export const dynamic = "force-dynamic";

export default async function sitemap(): Promise<MetadataRoute.Sitemap> {
  const base = publicSiteUrl();
  const [artifacts, natives] = await Promise.all([
    fetchArtifacts(100),
    fetchNativeIndex(1500),
  ]);

  const entries: MetadataRoute.Sitemap = [
    {
      url: `${base}/`,
      changeFrequency: "hourly",
      priority: 1.0,
    },
    {
      url: `${base}/feed.xml`,
      changeFrequency: "hourly",
      priority: 0.7,
    },
  ];

  const seenBuilds = new Set<string>();
  for (const art of artifacts) {
    if (seenBuilds.has(art.build)) {
      continue;
    }
    seenBuilds.add(art.build);
    entries.push({
      url: `${base}/builds/${encodeURIComponent(art.build)}`,
      lastModified: new Date(art.discovered_at),
      changeFrequency: "daily",
      priority: 0.8,
    });
  }

  for (const item of natives) {
    entries.push({
      url: `${base}/natives/${encodeURIComponent(item.namespace)}/${encodeURIComponent(item.hash)}`,
      changeFrequency: "weekly",
      priority: 0.6,
    });
  }

  return entries;
}
