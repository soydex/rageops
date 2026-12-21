"use client";

import { ArrowUpRight, Layers } from "lucide-react";
import Link from "next/link";
import { useState } from "react";
import { Badge, Chip } from "@/components/ui/primitives";
import { COPY, type Locale } from "@/lib/i18n";
import type { ArtifactRecord, Platform } from "@/lib/types";

interface ArtifactsFeedProps {
  artifacts: ArtifactRecord[];
  locale: Locale;
}

type FilterValue = "all" | Platform;

function platformBadgeVariant(
  platform: Platform,
): "primary" | "info" | "warning" | "neutral" {
  switch (platform) {
    case "fivem-enhanced":
      return "primary";
    case "sixm":
      return "info";
    case "redm":
      return "warning";
    default:
      return "neutral";
  }
}

function formatDate(iso: string, locale: Locale): string {
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) {
    return "—";
  }
  return new Intl.DateTimeFormat(locale === "fr" ? "fr-FR" : "en-US", {
    day: "2-digit",
    month: "short",
    hour: "2-digit",
    minute: "2-digit",
  }).format(d);
}

export function ArtifactsFeed({ artifacts, locale }: ArtifactsFeedProps) {
  const t = COPY[locale];
  const [filter, setFilter] = useState<FilterValue>("all");

  const filtered =
    filter === "all"
      ? artifacts
      : artifacts.filter((item) => item.platform === filter);

  const filters: Array<{ value: FilterValue; label: string }> = [
    { value: "all", label: t.allTag },
    { value: "fivem-enhanced", label: t.enhancedTag },
    { value: "fivem-legacy", label: t.legacyTag },
    { value: "sixm", label: t.sixmTag },
    { value: "redm", label: t.redmTag },
  ];

  return (
    <section
      id="builds"
      className="reveal-3 flex flex-col rounded-2xl border border-border bg-card/65 p-5 backdrop-blur-sm"
    >
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <div className="flex items-center gap-2">
            <Layers className="size-4 text-primary-400" />
            <h2 className="text-base font-semibold tracking-tight text-foreground">
              {t.artifactsTitle}
            </h2>
          </div>
          <p className="mt-1 text-xs text-muted-foreground">
            {t.artifactsDesc}
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-1.5">
          {filters.map((item) => (
            <Chip
              key={item.value}
              active={filter === item.value}
              onClick={() => setFilter(item.value)}
            >
              {item.label}
            </Chip>
          ))}
        </div>
      </div>

      <div className="mt-4 divide-y divide-border/70">
        {filtered.slice(0, 14).map((item) => (
          <div
            key={item.id}
            className="flex items-start justify-between gap-3 py-2.5 first:pt-0 last:pb-0"
          >
            <div className="min-w-0 space-y-1">
              <div className="flex flex-wrap items-center gap-1.5">
                <Badge variant={platformBadgeVariant(item.platform)}>
                  {item.platform}
                </Badge>
                <Link
                  href={`/builds/${encodeURIComponent(item.build)}`}
                  className="rounded border border-border bg-background/70 px-1.5 py-0.5 font-mono text-[11px] font-semibold text-foreground transition-colors hover:border-primary-700 hover:text-primary-300"
                >
                  {item.build}
                </Link>
                <span className="font-mono text-[11px] text-muted-foreground-subtle">
                  {item.channel} · {item.os}
                </span>
              </div>
              {item.summary && (
                <p className="truncate text-xs text-muted-foreground">
                  {item.summary}
                </p>
              )}
            </div>

            <div className="flex shrink-0 items-center gap-2">
              <span className="hidden font-mono text-[11px] text-muted-foreground-subtle sm:inline">
                {formatDate(item.discovered_at, locale)}
              </span>
              {item.download_url && (
                <a
                  href={item.download_url}
                  target="_blank"
                  rel="noreferrer"
                  className="inline-flex size-7 items-center justify-center rounded-lg border border-border bg-background/70 text-muted-foreground transition-colors hover:border-primary-700 hover:text-primary-300"
                  aria-label={item.build}
                >
                  <ArrowUpRight className="size-3.5" />
                </a>
              )}
            </div>
          </div>
        ))}
      </div>
    </section>
  );
}
