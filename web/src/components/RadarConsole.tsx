"use client";

import {
  Activity,
  AlertTriangle,
  Cpu,
  Radar,
  Rss,
  Server,
  Tag,
} from "lucide-react";
import Link from "next/link";
import { useCallback, useEffect, useState } from "react";
import { AnnouncementsCard } from "@/components/AnnouncementsCard";
import { ArtifactsFeed } from "@/components/ArtifactsFeed";
import { EcosystemHero } from "@/components/EcosystemHero";
import { EcosystemHistoryChart } from "@/components/EcosystemHistoryChart";
import { NativeExplorer } from "@/components/NativeExplorer";
import { Badge, Chip } from "@/components/ui/primitives";
import { COPY, type Locale } from "@/lib/i18n";
import type { EcosystemSnapshot, OverviewResponse } from "@/lib/types";

interface RadarConsoleProps {
  initialData: OverviewResponse | null;
  initialHistory: EcosystemSnapshot[];
}

export function RadarConsole({
  initialData,
  initialHistory,
}: RadarConsoleProps) {
  const [data, setData] = useState<OverviewResponse | null>(initialData);
  const [history, setHistory] = useState<EcosystemSnapshot[]>(initialHistory);
  const [locale, setLocale] = useState<Locale>("fr");
  const [scope, setScope] = useState<"global" | "fr">("global");
  const [streamState, setStreamState] = useState<"live" | "sync" | "offline">(
    initialData ? "live" : "offline",
  );

  const t = COPY[locale];

  const refreshOverview = useCallback(async () => {
    try {
      const [overviewRes, historyRes] = await Promise.all([
        fetch("/api/overview", { cache: "no-store" }),
        fetch("/api/ecosystem/history?limit=96", { cache: "no-store" }),
      ]);
      if (!overviewRes.ok) {
        setStreamState("offline");
        return;
      }
      const next = (await overviewRes.json()) as OverviewResponse;
      setData(next);
      if (historyRes.ok) {
        setHistory((await historyRes.json()) as EcosystemSnapshot[]);
      }
      setStreamState("live");
    } catch {
      setStreamState("offline");
    }
  }, []);

  useEffect(() => {
    const source = new EventSource("/api/events");
    source.onopen = () => setStreamState("live");
    source.addEventListener("radar", () => {
      void refreshOverview();
    });
    source.onerror = () => {
      setStreamState("sync");
    };

    const interval = setInterval(() => {
      void refreshOverview();
    }, 60000);

    return () => {
      source.close();
      clearInterval(interval);
    };
  }, [refreshOverview]);

  const enhancedBuilds =
    data?.latest_artifacts
      .filter((a) => a.platform === "fivem-enhanced")
      .slice(0, 4) ?? [];
  const legacyChannels =
    data?.latest_artifacts
      .filter(
        (a) =>
          a.platform === "fivem-legacy" &&
          a.os === "linux" &&
          (a.channel === "recommended" || a.channel === "latest"),
      )
      .slice(0, 2) ?? [];

  const maxBuildCount = data?.ecosystem?.top_builds[0]?.count ?? 1;

  return (
    <div className="min-h-screen flex flex-col">
      <header className="sticky top-0 z-30 backdrop-blur-md">
        <div className="mx-auto flex max-w-7xl items-center justify-between gap-4 px-4 py-3 sm:px-6">
          <div className="flex items-center gap-3">
            <div className="flex size-8 items-center justify-center rounded-lg border border-primary-800/80 bg-primary-950/60 text-primary-300">
              <Radar className="size-4" />
            </div>
            <div className="flex items-center gap-2">
              <span className="font-mono text-sm font-semibold tracking-wider text-foreground">
                RAGEOPS
              </span>
              <Badge variant="primary">RADAR</Badge>
            </div>
          </div>

          <nav className="hidden items-center gap-5 text-xs text-muted-foreground md:flex">
            <a href="#ecosystem" className="hover:text-foreground">
              {t.navOverview}
            </a>
            <a href="#natives" className="hover:text-foreground">
              {t.navNatives}
            </a>
            <a href="#builds" className="hover:text-foreground">
              {t.navBuilds}
            </a>
            <a href="#announcements" className="hover:text-foreground">
              {t.navAnnouncements}
            </a>
          </nav>

          <div className="flex items-center gap-2">
            <span className="inline-flex items-center gap-1.5 rounded-full border border-border bg-card/80 px-2.5 py-1 font-mono text-[11px] text-muted-foreground">
              <span
                className={`size-1.5 rounded-full ${
                  streamState === "live"
                    ? "bg-success-400 animate-pulse"
                    : streamState === "sync"
                      ? "bg-warning-400"
                      : "bg-danger-400"
                }`}
              />
              {streamState === "live"
                ? t.live
                : streamState === "sync"
                  ? t.reconnecting
                  : t.offline}
            </span>

            <div className="flex items-center gap-1">
              <Chip active={locale === "fr"} onClick={() => setLocale("fr")}>
                FR
              </Chip>
              <Chip active={locale === "en"} onClick={() => setLocale("en")}>
                EN
              </Chip>
            </div>

            <a
              href="/feed.xml"
              className="inline-flex size-8 items-center justify-center rounded-lg border border-border bg-card/70 text-muted-foreground transition-colors hover:border-warning-700 hover:text-warning-300"
              aria-label={t.rssFeed}
              title={t.rssFeed}
            >
              <Rss className="size-4" />
              <span className="sr-only">{t.rssFeed}</span>
            </a>

            <a
              href="https://github.com/soydex/rageops"
              target="_blank"
              rel="noreferrer"
              className="inline-flex size-8 items-center justify-center rounded-lg border border-border bg-card/70 text-muted-foreground transition-colors hover:border-secondary-600 hover:text-foreground"
              aria-label="GitHub soydex/rageops"
            >
              <svg
                viewBox="0 0 24 24"
                fill="currentColor"
                className="size-4"
                aria-hidden="true"
              >
                <path d="M12 2C6.477 2 2 6.484 2 12.017c0 4.425 2.865 8.18 6.839 9.504.5.092.682-.217.682-.483 0-.237-.008-.868-.013-1.703-2.782.605-3.369-1.343-3.369-1.343-.454-1.158-1.11-1.466-1.11-1.466-.908-.62.069-.608.069-.608 1.003.07 1.53 1.032 1.53 1.032.892 1.53 2.341 1.088 2.91.832.092-.647.35-1.088.636-1.338-2.22-.253-4.555-1.113-4.555-4.951 0-1.093.39-1.988 1.029-2.688-.103-.253-.446-1.272.098-2.65 0 0 .84-.27 2.75 1.026A9.564 9.564 0 0 1 12 6.844a9.59 9.59 0 0 1 2.504.337c1.909-1.296 2.747-1.027 2.747-1.027.546 1.379.202 2.398.1 2.651.64.7 1.028 1.595 1.028 2.688 0 3.848-2.339 4.695-4.566 4.943.359.309.678.92.678 1.855 0 1.338-.012 2.419-.012 2.747 0 .268.18.58.688.482A10.019 10.019 0 0 0 22 12.017C22 6.484 17.522 2 12 2Z" />
              </svg>
              <span className="sr-only">GitHub soydex/rageops</span>
            </a>
          </div>
        </div>
      </header>

      <main className="mx-auto flex w-full max-w-7xl flex-1 flex-col gap-6 px-4 py-6 sm:px-6">
        {!data ? (
          <div className="flex flex-col items-center justify-center gap-3 rounded-2xl border border-danger-surface-border bg-danger-surface px-6 py-16 text-center">
            <AlertTriangle className="size-8 text-danger-400" />
            <h1 className="text-lg font-semibold text-foreground">
              {t.offlineTitle}
            </h1>
            <p className="max-w-md text-xs text-muted-foreground">
              {t.offlineDesc}
            </p>
          </div>
        ) : (
          <>
            <section
              id="ecosystem"
              className="grid grid-cols-1 gap-6 lg:grid-cols-12"
            >
              <div className="lg:col-span-7">
                <EcosystemHero
                  ecosystem={data.ecosystem}
                  scope={scope}
                  onScopeChange={setScope}
                  locale={locale}
                />
              </div>

              <div className="reveal-1 flex flex-col justify-between gap-5 rounded-2xl border border-border bg-card/65 p-5 backdrop-blur-sm lg:col-span-5">
                <div>
                  <div className="flex items-center gap-2">
                    <Cpu className="size-4 text-primary-400" />
                    <h2 className="text-base font-semibold tracking-tight text-foreground">
                      {t.activeBuildsTitle}
                    </h2>
                  </div>
                  <p className="mt-1 text-xs text-muted-foreground">
                    {t.activeBuildsDesc}
                  </p>

                  <div className="mt-4 grid grid-cols-2 gap-2.5">
                    {legacyChannels.map((ch) => (
                      <Link
                        key={ch.id}
                        href={`/builds/${encodeURIComponent(ch.build)}`}
                        className="rounded-xl border border-border/80 bg-background/60 p-3 transition-colors hover:border-primary-700"
                      >
                        <div className="flex items-center justify-between text-[11px] text-muted-foreground">
                          <span className="uppercase">{ch.channel}</span>
                          <span>Linux</span>
                        </div>
                        <div className="mt-1.5 font-mono text-xl font-semibold text-foreground">
                          {ch.build}
                        </div>
                        {ch.txadmin_version && (
                          <div className="mt-1 font-mono text-[10px] text-muted-foreground-subtle">
                            txAdmin {ch.txadmin_version}
                          </div>
                        )}
                      </Link>
                    ))}
                  </div>

                  {enhancedBuilds.length > 0 && (
                    <div className="mt-4 space-y-2">
                      <div className="font-mono text-[11px] uppercase tracking-wider text-muted-foreground-subtle">
                        FiveM Enhanced · early-access
                      </div>
                      <div className="flex flex-wrap gap-2">
                        {enhancedBuilds.map((item) => (
                          <Link
                            key={item.id}
                            href={`/builds/${encodeURIComponent(item.build)}`}
                            className="flex items-center gap-2 rounded-lg border border-primary-900/70 bg-primary-950/35 px-2.5 py-1.5 transition-colors hover:border-primary-600"
                          >
                            <span className="font-mono text-xs font-semibold text-primary-200">
                              {item.build}
                            </span>
                            {item.summary && (
                              <span className="font-mono text-[10px] text-muted-foreground">
                                {item.summary
                                  .replace("Observed on ", "")
                                  .replace(
                                    " live fivem-enhanced servers via master list",
                                    " srv",
                                  )}
                              </span>
                            )}
                          </Link>
                        ))}
                      </div>
                    </div>
                  )}
                </div>

                <div className="border-t border-border/70 pt-4">
                  <div className="mb-2 flex items-center justify-between">
                    <span className="flex items-center gap-1.5 text-xs font-medium text-foreground">
                      <Activity className="size-3.5 text-success-400" />
                      {t.stabilityTitle}
                    </span>
                    <Badge variant="neutral">rageops-agent</Badge>
                  </div>
                  {data.stability.length === 0 ? (
                    <p className="rounded-xl border border-dashed border-border bg-background/40 p-3 text-xs leading-relaxed text-muted-foreground">
                      {t.stabilityEmpty}
                    </p>
                  ) : (
                    <div className="space-y-2">
                      {data.stability.slice(0, 4).map((row) => (
                        <div
                          key={`${row.platform}-${row.server_build}`}
                          className="flex items-center justify-between rounded-lg border border-border/70 bg-background/60 px-3 py-2 text-xs"
                        >
                          <div className="flex items-center gap-2">
                            <span className="font-mono font-semibold text-foreground">
                              {row.server_build}
                            </span>
                            <span className="text-[11px] text-muted-foreground-subtle">
                              {row.reporting_agents} nodes
                            </span>
                          </div>
                          <div className="flex items-center gap-2 font-mono">
                            {row.avg_tick_p95_ms !== null && (
                              <span className="text-[11px] text-muted-foreground">
                                p95 {row.avg_tick_p95_ms.toFixed(1)}ms
                              </span>
                            )}
                            <Badge
                              variant={
                                row.stability_score >= 90
                                  ? "success"
                                  : row.stability_score >= 70
                                    ? "warning"
                                    : "danger"
                              }
                            >
                              {row.stability_score}/100
                            </Badge>
                          </div>
                        </div>
                      ))}
                    </div>
                  )}
                </div>
              </div>
            </section>

            <EcosystemHistoryChart
              history={history}
              scope={scope}
              locale={locale}
            />

            <NativeExplorer
              indexedCount={data.indexed_natives}
              diffs={data.latest_native_diffs}
              locale={locale}
            />

            <div className="grid grid-cols-1 gap-6 lg:grid-cols-12">
              <div className="lg:col-span-7">
                <ArtifactsFeed
                  artifacts={data.latest_artifacts}
                  locale={locale}
                />
              </div>
              <div className="lg:col-span-5">
                <AnnouncementsCard
                  announcements={data.latest_announcements}
                  locale={locale}
                />
              </div>
            </div>

            {data.ecosystem && (
              <section className="grid grid-cols-1 gap-6 lg:grid-cols-12">
                <div className="rounded-2xl border border-border bg-card/65 p-5 backdrop-blur-sm lg:col-span-6">
                  <div className="flex items-center gap-2">
                    <Server className="size-4 text-info-400" />
                    <h2 className="text-sm font-semibold text-foreground">
                      {t.topBuildsTitle}
                    </h2>
                  </div>
                  <div className="mt-4 space-y-2.5">
                    {data.ecosystem.top_builds.slice(0, 8).map((b) => {
                      const pct = Math.max((b.count / maxBuildCount) * 100, 2);
                      const isEnhanced = b.key.startsWith("b");
                      return (
                        <div key={b.key} className="space-y-1">
                          <div className="flex items-center justify-between font-mono text-xs">
                            <span
                              className={
                                isEnhanced
                                  ? "font-semibold text-primary-300"
                                  : "text-foreground"
                              }
                            >
                              {b.key}
                            </span>
                            <span className="text-muted-foreground tabular-nums">
                              {b.count.toLocaleString(
                                locale === "fr" ? "fr-FR" : "en-US",
                              )}
                            </span>
                          </div>
                          <div className="h-1.5 overflow-hidden rounded-full bg-secondary-800/80">
                            <div
                              className={`h-full rounded-full ${
                                isEnhanced
                                  ? "bg-primary-400"
                                  : "bg-secondary-400"
                              }`}
                              style={{ width: `${pct}%` }}
                            />
                          </div>
                        </div>
                      );
                    })}
                  </div>
                </div>

                <div className="rounded-2xl border border-border bg-card/65 p-5 backdrop-blur-sm lg:col-span-6">
                  <div className="flex items-center gap-2">
                    <Tag className="size-4 text-primary-400" />
                    <h2 className="text-sm font-semibold text-foreground">
                      {t.topTagsTitle}
                    </h2>
                  </div>
                  <div className="mt-4 flex flex-wrap gap-2">
                    {data.ecosystem.top_tags.slice(0, 20).map((tag) => (
                      <span
                        key={tag.key}
                        className="inline-flex items-center gap-1.5 rounded-lg border border-border bg-background/70 px-2.5 py-1 font-mono text-xs text-foreground"
                      >
                        <span>#{tag.key}</span>
                        <span className="text-[11px] text-muted-foreground-subtle">
                          {tag.count.toLocaleString(
                            locale === "fr" ? "fr-FR" : "en-US",
                          )}
                        </span>
                      </span>
                    ))}
                  </div>
                </div>
              </section>
            )}
          </>
        )}
      </main>

      <footer className="mt-8 border-t border-border/80 bg-background/70">
        <div className="mx-auto flex max-w-7xl flex-wrap items-center justify-between gap-4 px-4 py-4 text-xs text-muted-foreground sm:px-6">
          <div className="flex flex-wrap items-center gap-3">
            <span className="font-mono font-medium text-foreground">
              {t.collectorsTitle}
            </span>
            {data?.collectors.map((c) => (
              <span
                key={c.name}
                className="inline-flex items-center gap-1.5 font-mono text-[11px]"
              >
                <span
                  className={`size-1.5 rounded-full ${
                    c.last_error ? "bg-danger-400" : "bg-success-400"
                  }`}
                />
                {c.name}
                <span className="text-muted-foreground-subtle">
                  ({c.items_processed})
                </span>
              </span>
            ))}
          </div>
          <div className="font-mono text-[11px] text-muted-foreground-subtle">
            rageops v{data?.version ?? "0.1.0"} · {t.openSource}
          </div>
        </div>
        <div className="border-t border-border/50">
          <div className="mx-auto max-w-7xl px-4 py-2.5 text-[11px] text-muted-foreground-subtle sm:px-6">
            {t.disclaimer}
          </div>
        </div>
      </footer>
    </div>
  );
}
