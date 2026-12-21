import { NextResponse } from "next/server";
import { fetchEcosystemHistory } from "@/lib/radar";

export const dynamic = "force-dynamic";

export async function GET(request: Request) {
  const url = new URL(request.url);
  const limit = Number(url.searchParams.get("limit") || "96");
  const history = await fetchEcosystemHistory(
    Number.isFinite(limit) ? limit : 96,
  );
  return NextResponse.json(history);
}
