"use client";

import { TrendingUp } from "lucide-react";
import { useState } from "react";
import {
  Area,
  AreaChart,
  CartesianGrid,
  ResponsiveContainer,
  Tooltip,
  XAxis,
  YAxis,
} from "recharts";
import { Chip } from "@/components/ui/primitives";
import { COPY, type Locale } from "@/lib/i18n";
import type { EcosystemSnapshot } from "@/lib/types";

interface EcosystemHistoryChartProps {
  history: EcosystemSnapshot[];
  scope: "global" | "fr";
  locale: Locale;
}

export function EcosystemHistoryChart({
  history,
  scope,
  locale,
}: EcosystemHistoryChartProps) {
  const t = COPY[locale];
  const [metric, setMetric] = useState<"servers" | "players">("servers");

  const ordered = [...history].reverse();
  const points = ordered.map((snap) => {
    const d = new Date(snap.captured_at);
    const label = Number.isNaN(d.getTime())
      ? "—"
      : new Intl.DateTimeFormat(locale === "fr" ? "fr-FR" : "en-US", {
          day: "2-digit",
          month: "2-digit",
          hour: "2-digit",
          minute: "2-digit",
        }).format(d);

    const byPlatform =
      scope === "fr"
        ? metric === "servers"
          ? snap.fr_by_platform_servers
          : snap.fr_by_platform_players
        : metric === "servers"
          ? snap.by_platform_servers
          : snap.by_platform_players;

    return {
      label,
      enhanced: byPlatform["fivem-enhanced"] ?? 0,
      legacy: byPlatform["fivem-legacy"] ?? 0,
      redm: byPlatform.redm ?? 0,
      sixm: byPlatform.sixm ?? 0,
    };
  });

  return (
    <section className="reveal-2 rounded-2xl border border-border bg-card/65 p-5 backdrop-blur-sm">
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <div className="flex items-center gap-2">
            <TrendingUp className="size-4 text-primary-400" />
            <h2 className="text-base font-semibold tracking-tight text-foreground">
              {t.historyTitle}
            </h2>
          </div>
          <p className="mt-1 text-xs text-muted-foreground">
            {t.historyDesc} · {scope === "fr" ? t.scopeFr : t.scopeGlobal}
          </p>
        </div>

        <div className="flex items-center gap-1.5">
          <Chip
            active={metric === "servers"}
            onClick={() => setMetric("servers")}
          >
            {t.historyServers}
          </Chip>
          <Chip
            active={metric === "players"}
            onClick={() => setMetric("players")}
          >
            {t.historyPlayers}
          </Chip>
        </div>
      </div>

      {points.length < 2 ? (
        <div className="mt-4 flex flex-wrap items-center justify-between gap-3 rounded-xl border border-dashed border-border bg-background/40 px-4 py-6 text-xs text-muted-foreground">
          <span>{t.historySinglePoint}</span>
          {points[0] && (
            <div className="flex flex-wrap items-center gap-3 font-mono text-[11px] text-foreground">
              <span className="text-primary-300">
                Enhanced: {points[0].enhanced.toLocaleString()}
              </span>
              <span className="text-secondary-300">
                Legacy: {points[0].legacy.toLocaleString()}
              </span>
              <span className="text-warning-300">
                RedM: {points[0].redm.toLocaleString()}
              </span>
            </div>
          )}
        </div>
      ) : (
        <div className="mt-4 h-64 w-full">
          <ResponsiveContainer width="100%" height="100%">
            <AreaChart
              data={points}
              margin={{ top: 8, right: 12, left: 0, bottom: 0 }}
            >
              <defs>
                <linearGradient id="enhancedFill" x1="0" y1="0" x2="0" y2="1">
                  <stop
                    offset="5%"
                    stopColor="var(--color-primary-400)"
                    stopOpacity={0.35}
                  />
                  <stop
                    offset="95%"
                    stopColor="var(--color-primary-400)"
                    stopOpacity={0}
                  />
                </linearGradient>
                <linearGradient id="legacyFill" x1="0" y1="0" x2="0" y2="1">
                  <stop
                    offset="5%"
                    stopColor="var(--color-secondary-400)"
                    stopOpacity={0.22}
                  />
                  <stop
                    offset="95%"
                    stopColor="var(--color-secondary-400)"
                    stopOpacity={0}
                  />
                </linearGradient>
              </defs>
              <CartesianGrid
                stroke="var(--border)"
                strokeDasharray="3 3"
                vertical={false}
              />
              <XAxis
                dataKey="label"
                stroke="var(--muted-foreground)"
                fontSize={11}
                tickLine={false}
                axisLine={false}
              />
              <YAxis
                stroke="var(--muted-foreground)"
                fontSize={11}
                tickLine={false}
                axisLine={false}
                width={52}
              />
              <Tooltip
                contentStyle={{
                  backgroundColor: "var(--card)",
                  border: "1px solid var(--border)",
                  borderRadius: "10px",
                  fontSize: "12px",
                  color: "var(--foreground)",
                }}
              />
              <Area
                type="monotone"
                dataKey="legacy"
                name="FiveM Legacy"
                stroke="var(--color-secondary-400)"
                fill="url(#legacyFill)"
                strokeWidth={1.75}
              />
              <Area
                type="monotone"
                dataKey="enhanced"
                name="FiveM Enhanced"
                stroke="var(--color-primary-400)"
                fill="url(#enhancedFill)"
                strokeWidth={2}
              />
              <Area
                type="monotone"
                dataKey="redm"
                name="RedM"
                stroke="var(--color-warning-400)"
                fill="none"
                strokeWidth={1.5}
              />
              <Area
                type="monotone"
                dataKey="sixm"
                name="SixM"
                stroke="var(--color-tertiary-400)"
                fill="none"
                strokeWidth={2}
              />
            </AreaChart>
          </ResponsiveContainer>
        </div>
      )}
    </section>
  );
}
