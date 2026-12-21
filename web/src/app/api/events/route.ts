import { radarBaseUrl } from "@/lib/radar";

export const dynamic = "force-dynamic";

export async function GET(request: Request) {
  try {
    const upstream = await fetch(`${radarBaseUrl()}/api/v1/events`, {
      headers: { Accept: "text/event-stream" },
      cache: "no-store",
      signal: request.signal,
    });
    if (!upstream.ok || !upstream.body) {
      return new Response("upstream unavailable", { status: 503 });
    }
    return new Response(upstream.body, {
      headers: {
        "Content-Type": "text/event-stream; charset=utf-8",
        "Cache-Control": "no-cache, no-transform",
        Connection: "keep-alive",
        "X-Accel-Buffering": "no",
      },
    });
  } catch {
    return new Response("upstream unavailable", { status: 503 });
  }
}
