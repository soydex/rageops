import { RadarConsole } from "@/components/RadarConsole";
import {
  fetchArtifacts,
  fetchEcosystemHistory,
  fetchOverview,
} from "@/lib/radar";

export const dynamic = "force-dynamic";

export default async function HomePage() {
  const [overview, artifacts, history] = await Promise.all([
    fetchOverview(),
    fetchArtifacts(40),
    fetchEcosystemHistory(96),
  ]);

  const initialData = overview
    ? {
        ...overview,
        latest_artifacts:
          artifacts.length > 0 ? artifacts : overview.latest_artifacts,
      }
    : null;

  return <RadarConsole initialData={initialData} initialHistory={history} />;
}
