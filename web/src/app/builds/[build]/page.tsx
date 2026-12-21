import {
  Activity,
  ArrowLeft,
  ArrowUpRight,
  Server,
  Terminal,
} from "lucide-react";
import type { Metadata } from "next";
import Link from "next/link";
import { notFound } from "next/navigation";
import { Badge, GlowCard } from "@/components/ui/primitives";
import { fetchBuildDetail, publicSiteUrl } from "@/lib/radar";

export const dynamic = "force-dynamic";

interface PageProps {
  params: Promise<{ build: string }>;
}

export async function generateMetadata({
  params,
}: PageProps): Promise<Metadata> {
  const { build } = await params;
  const detail = await fetchBuildDetail(build);
  if (!detail) {
    return { title: "Build introuvable — rageops Radar" };
  }
  const primaryPlatform = detail.records[0]?.platform ?? "cfx-server";
  const canonical = `${publicSiteUrl()}/builds/${encodeURIComponent(detail.build)}`;
  return {
    title: `Build ${detail.build} (${primaryPlatform}) — rageops Radar`,
    description: `Suivi du build RAGE / Cfx.re ${detail.build} : ${detail.live_server_count} serveurs actifs sur la master-list, artifacts et indice de stabilité communautaire.`,
    alternates: { canonical },
  };
}

export default async function BuildDetailPage({ params }: PageProps) {
  const { build } = await params;
  const detail = await fetchBuildDetail(build);
  if (!detail) {
    notFound();
  }

  const primaryPlatform = detail.records[0]?.platform ?? "fivem-enhanced";

  return (
    <div className="mx-auto flex min-h-screen max-w-5xl flex-col gap-6 px-4 py-8 sm:px-6">
      <div className="flex items-center justify-between gap-4">
        <Link
          href="/"
          className="inline-flex items-center gap-2 rounded-lg border border-border bg-card/70 px-3 py-1.5 text-xs text-muted-foreground transition-colors hover:border-primary-700 hover:text-foreground"
        >
          <ArrowLeft className="size-3.5" />
          <span>rageops Radar</span>
        </Link>
        <Badge variant="primary">{primaryPlatform}</Badge>
      </div>

      <GlowCard sheen className="space-y-4">
        <div className="flex flex-wrap items-center justify-between gap-4">
          <div className="space-y-1">
            <span className="font-mono text-xs uppercase tracking-wider text-muted-foreground-subtle">
              RAGE / Cfx.re Server Build
            </span>
            <h1 className="font-doto text-4xl font-bold tracking-tight text-foreground">
              {detail.build}
            </h1>
          </div>

          <div className="rounded-xl border border-border/80 bg-background/70 px-4 py-3 text-right">
            <div className="flex items-center justify-end gap-1.5 text-xs text-muted-foreground">
              <Server className="size-3.5 text-primary-400" />
              <span>Serveurs actifs</span>
            </div>
            <div className="mt-1 font-mono text-2xl font-bold text-foreground">
              {detail.live_server_count.toLocaleString("fr-FR")}
            </div>
          </div>
        </div>
      </GlowCard>

      <section className="rounded-2xl border border-border bg-card/65 p-5">
        <h2 className="text-sm font-semibold text-foreground">
          Artifacts & sources détectées ({detail.records.length})
        </h2>
        <div className="mt-3 divide-y divide-border/70">
          {detail.records.map((rec) => (
            <div
              key={rec.id}
              className="flex flex-wrap items-center justify-between gap-3 py-3 first:pt-0 last:pb-0"
            >
              <div className="space-y-1">
                <div className="flex flex-wrap items-center gap-2">
                  <Badge variant="primary">{rec.platform}</Badge>
                  <Badge variant="neutral">{rec.channel}</Badge>
                  <span className="font-mono text-xs text-muted-foreground">
                    {rec.os}
                  </span>
                  {rec.txadmin_version && (
                    <span className="font-mono text-xs text-muted-foreground-subtle">
                      txAdmin {rec.txadmin_version}
                    </span>
                  )}
                </div>
                {rec.summary && (
                  <p className="text-xs text-muted-foreground">{rec.summary}</p>
                )}
              </div>

              {rec.download_url && (
                <a
                  href={rec.download_url}
                  target="_blank"
                  rel="noreferrer"
                  className="inline-flex items-center gap-1.5 rounded-lg border border-border bg-background/70 px-3 py-1.5 font-mono text-xs text-foreground transition-colors hover:border-primary-700 hover:text-primary-300"
                >
                  <span>Source</span>
                  <ArrowUpRight className="size-3.5" />
                </a>
              )}
            </div>
          ))}
        </div>
      </section>

      <section className="rounded-2xl border border-border bg-card/65 p-5">
        <div className="flex items-center gap-2">
          <Activity className="size-4 text-success-400" />
          <h2 className="text-sm font-semibold text-foreground">
            Indice de stabilité (rageops-agent)
          </h2>
        </div>
        {detail.stability.length === 0 ? (
          <p className="mt-3 text-xs text-muted-foreground">
            Aucun nœud rageops-agent n&apos;a encore publié de télémétrie opt-in
            pour le build {detail.build}.
          </p>
        ) : (
          <div className="mt-3 grid grid-cols-1 gap-3 sm:grid-cols-2">
            {detail.stability.map((st) => (
              <div
                key={`${st.platform}-${st.server_build}`}
                className="rounded-xl border border-border/80 bg-background/60 p-4 font-mono text-xs"
              >
                <div className="flex items-center justify-between">
                  <span className="text-muted-foreground">Score</span>
                  <Badge
                    variant={
                      st.stability_score >= 90
                        ? "success"
                        : st.stability_score >= 70
                          ? "warning"
                          : "danger"
                    }
                  >
                    {st.stability_score} / 100
                  </Badge>
                </div>
                <div className="mt-2 space-y-1 text-muted-foreground">
                  <div>Agents: {st.reporting_agents}</div>
                  <div>Rapports: {st.total_reports}</div>
                  <div>Crashs 24h: {st.total_crashes_24h}</div>
                </div>
              </div>
            ))}
          </div>
        )}
      </section>

      <section className="rounded-2xl border border-border bg-card/65 p-5">
        <div className="flex items-center gap-2">
          <Terminal className="size-4 text-primary-400" />
          <h2 className="text-sm font-semibold text-foreground">
            Basculer un serveur Linux avec rageops-agent
          </h2>
        </div>
        <pre className="mt-3 overflow-x-auto rounded-xl border border-border/80 bg-terminal/90 p-3.5 font-mono text-xs text-primary-200">
          <code>{`rageops-agent artifacts switch ${detail.build} --restart true --auto-rollback true`}</code>
        </pre>
      </section>
    </div>
  );
}
