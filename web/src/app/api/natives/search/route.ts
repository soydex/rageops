import { NextResponse } from "next/server";
import { searchNatives } from "@/lib/radar";

export const dynamic = "force-dynamic";

export async function GET(request: Request) {
  const url = new URL(request.url);
  const q = (url.searchParams.get("q") || "").trim();
  const limit = Number(url.searchParams.get("limit") || "30");
  if (q.length < 2) {
    return NextResponse.json([]);
  }
  try {
    const entries = await searchNatives(q, Number.isFinite(limit) ? limit : 30);
    return NextResponse.json(entries);
  } catch {
    return NextResponse.json([], { status: 503 });
  }
}
