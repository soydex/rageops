"use client";

import { ArrowUpRight, Megaphone } from "lucide-react";
import { Badge } from "@/components/ui/primitives";
import { COPY, type Locale } from "@/lib/i18n";
import type { ForumAnnouncement } from "@/lib/types";

interface AnnouncementsCardProps {
  announcements: ForumAnnouncement[];
  locale: Locale;
}

function formatDay(iso: string, locale: Locale): string {
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) {
    return "—";
  }
  return new Intl.DateTimeFormat(locale === "fr" ? "fr-FR" : "en-US", {
    day: "2-digit",
    month: "short",
    year: "numeric",
  }).format(d);
}

export function AnnouncementsCard({
  announcements,
  locale,
}: AnnouncementsCardProps) {
  const t = COPY[locale];

  return (
    <section
      id="announcements"
      className="reveal-3 flex flex-col rounded-2xl border border-border bg-card/65 p-5 backdrop-blur-sm"
    >
      <div className="flex items-center gap-2">
        <Megaphone className="size-4 text-warning-400" />
        <h2 className="text-base font-semibold tracking-tight text-foreground">
          {t.announcementsTitle}
        </h2>
      </div>
      <p className="mt-1 text-xs text-muted-foreground">
        {t.announcementsDesc}
      </p>

      <div className="mt-4 divide-y divide-border/70">
        {announcements.slice(0, 10).map((post) => (
          <a
            key={post.topic_id}
            href={post.url}
            target="_blank"
            rel="noreferrer"
            className="group flex items-start justify-between gap-3 py-2.5 transition-colors first:pt-0 last:pb-0"
          >
            <div className="min-w-0 space-y-1">
              <div className="flex flex-wrap items-center gap-1.5">
                <Badge
                  variant={post.relevance_score >= 4 ? "warning" : "neutral"}
                >
                  {post.category}
                </Badge>
                {post.matched_keywords.map((kw) => (
                  <span
                    key={kw}
                    className="rounded border border-primary-900/70 bg-primary-950/50 px-1.5 py-0.5 font-mono text-[10px] text-primary-300"
                  >
                    {kw}
                  </span>
                ))}
              </div>
              <p className="line-clamp-1 text-xs font-medium text-foreground group-hover:text-primary-300">
                {post.title}
              </p>
            </div>

            <div className="flex shrink-0 items-center gap-1.5 font-mono text-[11px] text-muted-foreground-subtle">
              <span>{formatDay(post.created_at, locale)}</span>
              <ArrowUpRight className="size-3.5 transition-transform group-hover:-translate-y-0.5 group-hover:translate-x-0.5 group-hover:text-primary-300" />
            </div>
          </a>
        ))}
      </div>
    </section>
  );
}
