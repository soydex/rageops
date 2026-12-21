import { radarBaseUrl } from "@/lib/radar";

export const dynamic = "force-dynamic";

export async function GET() {
  try {
    const res = await fetch(`${radarBaseUrl()}/api/v1/feed.xml`, {
      cache: "no-store",
      signal: AbortSignal.timeout(5000),
    });
    if (!res.ok) {
      return new Response("feed unavailable", { status: 503 });
    }
    const xml = await res.text();
    return new Response(xml, {
      headers: {
        "Content-Type": "application/atom+xml; charset=utf-8",
        "Cache-Control": "public, max-age=180, stale-while-revalidate=60",
      },
    });
  } catch {
    return new Response("feed unavailable", { status: 503 });
  }
}
