"use client";

import { Globe, MapPin, Radio, ShieldCheck, Users } from "lucide-react";
import { Badge, Chip, GlowCard } from "@/components/ui/primitives";
import { COPY, type Locale } from "@/lib/i18n";
import type { EcosystemSnapshot } from "@/lib/types";

interface EcosystemHeroProps {
  ecosystem: EcosystemSnapshot | null;
  scope: "global" | "fr";
  onScopeChange: (scope: "global" | "fr") => void;
  locale: Locale;
}

const PLATFORM_META = [
  {
    key: "fivem-legacy",
    label: "FiveM Legacy",
    barClass: "bg-secondary-400",
    dotClass: "bg-secondary-400",
  },
  {
    key: "fivem-enhanced",
    label: "FiveM Enhanced (Gen9)",
    barClass: "bg-primary-400",
    dotClass: "bg-primary-400",
  },
  {
    key: "redm",
    label: "RedM",
    barClass: "bg-warning-400",
    dotClass: "bg-warning-400",
  },
  {
    key: "sixm",
    label: "SixM / GTA VI",
    barClass: "bg-tertiary-400",
    dotClass: "bg-tertiary-400",
  },
] as const;

function formatNumber(n: number, locale: Locale): string {
  return new Intl.NumberFormat(locale === "fr" ? "fr-FR" : "en-US").format(n);
}

function formatTime(iso: string, locale: Locale): string {
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) {
    return "—";
  }
  return new Intl.DateTimeFormat(locale === "fr" ? "fr-FR" : "en-US", {
    hour: "2-digit",
    minute: "2-digit",
    second: "2-digit",
  }).format(d);
}

export function EcosystemHero({
  ecosystem,
  scope,
  onScopeChange,
  locale,
}: EcosystemHeroProps) {
  const t = COPY[locale];

  const totalServers = ecosystem
    ? scope === "fr"
      ? ecosystem.fr_servers
      : ecosystem.total_servers
    : 0;
  const totalPlayers = ecosystem
    ? scope === "fr"
      ? ecosystem.fr_players
      : ecosystem.total_players
    : 0;

  const platformServers = ecosystem
    ? scope === "fr"
      ? ecosystem.fr_by_platform_servers
      : ecosystem.by_platform_servers
    : {};
  const platformPlayers = ecosystem
    ? scope === "fr"
      ? ecosystem.fr_by_platform_players
      : ecosystem.by_platform_players
    : {};

  const frSharePct =
    ecosystem && ecosystem.total_servers > 0
      ? ((ecosystem.fr_servers / ecosystem.total_servers) * 100).toFixed(1)
      : "0.0";

  const sixmServers = ecosystem?.by_platform_servers.sixm ?? 0;

  return (
    <GlowCard sheen className="reveal-1 flex flex-col justify-between gap-6">
      <div className="flex flex-wrap items-start justify-between gap-4">
        <div className="space-y-1.5">
          <div className="flex items-center gap-2">
            <Badge variant="primary">Cfx.re Master-List Protobuf</Badge>
            {ecosystem && (
              <span className="font-mono text-[11px] text-muted-foreground-subtle">
                {t.lastCaptured} {formatTime(ecosystem.captured_at, locale)}
              </span>
            )}
          </div>
          <h1 className="text-xl font-semibold tracking-tight text-foreground sm:text-2xl">
            {t.subtitle}
          </h1>
        </div>

        <div className="flex items-center gap-1.5">
          <Chip
            active={scope === "global"}
            onClick={() => onScopeChange("global")}
            className="inline-flex items-center gap-1.5"
          >
            <Globe className="size-3.5 shrink-0" />
            {t.scopeGlobal}
          </Chip>
          <Chip
            active={scope === "fr"}
            onClick={() => onScopeChange("fr")}
            className="inline-flex items-center gap-1.5"
          >
            <MapPin className="size-3.5 shrink-0" />
            {t.scopeFr}
          </Chip>
        </div>
      </div>

      <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
        <div className="rounded-xl border border-border/80 bg-background/60 p-4">
          <div className="flex items-center justify-between text-xs text-muted-foreground">
            <span>{t.servers}</span>
            <Radio className="size-3.5 text-primary-400" />
          </div>
          <div className="mt-2 font-doto text-4xl font-bold tracking-tight tabular-nums text-foreground">
            {formatNumber(totalServers, locale)}
          </div>
          <div className="mt-2 flex items-center gap-3 font-mono text-[11px] text-muted-foreground-subtle">
            <span>
              {t.frShare}: {frSharePct}%
            </span>
            <span>·</span>
            <span>
              {ecosystem?.decode_errors ?? 0} {t.decodeErrors}
            </span>
          </div>
        </div>

        <div className="rounded-xl border border-border/80 bg-background/60 p-4">
          <div className="flex items-center justify-between text-xs text-muted-foreground">
            <span>{t.players}</span>
            <Users className="size-3.5 text-success-400" />
          </div>
          <div className="mt-2 font-doto text-4xl font-bold tracking-tight tabular-nums text-foreground">
            {formatNumber(totalPlayers, locale)}
          </div>
          <div className="mt-2 font-mono text-[11px] text-muted-foreground-subtle">
            {scope === "fr"
              ? `Enhanced FR: ${formatNumber(ecosystem?.fr_by_platform_servers["fivem-enhanced"] ?? 0, locale)} srv`
              : `Enhanced: ${formatNumber(ecosystem?.by_platform_servers["fivem-enhanced"] ?? 0, locale)} srv`}
          </div>
        </div>
      </div>

      <div className="space-y-3">
        {PLATFORM_META.map((item) => {
          const srv = platformServers[item.key] ?? 0;
          const ply = platformPlayers[item.key] ?? 0;
          const pct = totalServers > 0 ? (srv / totalServers) * 100 : 0;
          const barWidth = srv > 0 ? Math.max(pct, 1.5) : 0;
          return (
            <div key={item.key} className="space-y-1.5">
              <div className="flex items-center justify-between text-xs">
                <span className="flex items-center gap-2 font-medium text-foreground">
                  <span className={`size-2 rounded-full ${item.dotClass}`} />
                  {item.label}
                </span>
                <span className="font-mono text-muted-foreground tabular-nums">
                  {formatNumber(srv, locale)} srv · {formatNumber(ply, locale)}{" "}
                  pl{" "}
                  <span className="text-muted-foreground-subtle">
                    ({pct.toFixed(1)}%)
                  </span>
                </span>
              </div>
              <div className="h-1.5 w-full overflow-hidden rounded-full bg-secondary-800/80">
                <div
                  className={`h-full rounded-full transition-all duration-500 ${item.barClass}`}
                  style={{ width: `${Math.min(barWidth, 100)}%` }}
                />
              </div>
            </div>
          );
        })}
      </div>

      <div className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-tertiary-900/70 bg-tertiary-950/25 px-3.5 py-2.5 text-xs">
        <div className="flex items-center gap-2 font-medium text-tertiary-200">
          <ShieldCheck className="size-4 text-tertiary-400" />
          <span>{t.sixmWatch}</span>
        </div>
        <span className="font-mono text-[11px] text-muted-foreground">
          {sixmServers > 0
            ? `${formatNumber(sixmServers, locale)} ${t.servers}`
            : t.sixmStandby}
        </span>
      </div>
    </GlowCard>
  );
}
