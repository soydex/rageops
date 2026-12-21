import { NextResponse } from "next/server";
import { fetchArtifacts, fetchOverview } from "@/lib/radar";

export const dynamic = "force-dynamic";

export async function GET() {
  const [overview, artifacts] = await Promise.all([
    fetchOverview(),
    fetchArtifacts(40),
  ]);
  if (!overview) {
    return NextResponse.json(
      { error: "rageops-radar unavailable" },
      { status: 503 },
    );
  }
  return NextResponse.json({
    ...overview,
    latest_artifacts:
      artifacts.length > 0 ? artifacts : overview.latest_artifacts,
  });
}
