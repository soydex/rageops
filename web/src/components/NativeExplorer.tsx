"use client";

import {
  ArrowUpRight,
  Check,
  Code2,
  Copy,
  GitCompare,
  Search,
} from "lucide-react";
import Link from "next/link";
import { useEffect, useRef, useState } from "react";
import {
  Badge,
  Chip,
  Shell,
  ShellBar,
  Spinner,
} from "@/components/ui/primitives";
import { COPY, type Locale } from "@/lib/i18n";
import type { NativeChangeKind, NativeDiff, NativeEntry } from "@/lib/types";

interface NativeExplorerProps {
  indexedCount: number;
  diffs: NativeDiff[];
  locale: Locale;
}

const PRESETS = [
  "ROUTING_BUCKET",
  "SET_SYNC",
  "GET_PLAYERS",
  "ONE_SYNC",
  "STATE_BAG",
];

function diffVariant(
  kind: NativeChangeKind,
): "success" | "danger" | "warning" | "info" {
  switch (kind) {
    case "added":
      return "success";
    case "removed":
      return "danger";
    case "renamed":
      return "warning";
    case "signature_changed":
      return "info";
  }
}

function buildSignature(entry: NativeEntry): string {
  const args = entry.params.map((p) => `${p.type} ${p.name}`).join(", ");
  return `${entry.name}(${args}) -> ${entry.return_type}`;
}

export function NativeExplorer({
  indexedCount,
  diffs,
  locale,
}: NativeExplorerProps) {
  const t = COPY[locale];
  const [tab, setTab] = useState<"search" | "diffs">("search");
  const [query, setQuery] = useState("ROUTING_BUCKET");
  const [results, setResults] = useState<NativeEntry[]>([]);
  const [loading, setLoading] = useState(false);
  const [copiedKey, setCopiedKey] = useState<string | null>(null);
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (
        e.key === "/" &&
        document.activeElement?.tagName !== "INPUT" &&
        document.activeElement?.tagName !== "TEXTAREA"
      ) {
        e.preventDefault();
        setTab("search");
        inputRef.current?.focus();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  useEffect(() => {
    const trimmed = query.trim();
    if (trimmed.length < 2) {
      setResults([]);
      return;
    }
    const controller = new AbortController();
    const timer = setTimeout(async () => {
      setLoading(true);
      try {
        const res = await fetch(
          `/api/natives/search?q=${encodeURIComponent(trimmed)}&limit=18`,
          { signal: controller.signal },
        );
        if (res.ok) {
          setResults((await res.json()) as NativeEntry[]);
        }
      } catch {
      } finally {
        setLoading(false);
      }
    }, 180);

    return () => {
      clearTimeout(timer);
      controller.abort();
    };
  }, [query]);

  const copySignature = async (key: string, signature: string) => {
    try {
      await navigator.clipboard.writeText(signature);
      setCopiedKey(key);
      setTimeout(() => setCopiedKey(null), 1500);
    } catch {}
  };

  return (
    <section
      id="natives"
      className="reveal-2 rounded-2xl border border-border bg-card/65 p-5 backdrop-blur-sm"
    >
      <div className="flex flex-wrap items-start justify-between gap-4">
        <div>
          <div className="flex items-center gap-2">
            <Code2 className="size-4 text-primary-400" />
            <h2 className="text-base font-semibold tracking-tight text-foreground">
              {t.nativesTitle}
            </h2>
            <Badge variant="neutral">
              {new Intl.NumberFormat(
                locale === "fr" ? "fr-FR" : "en-US",
              ).format(indexedCount)}
            </Badge>
          </div>
          <p className="mt-1 text-xs text-muted-foreground">
            {indexedCount.toLocaleString(locale === "fr" ? "fr-FR" : "en-US")}{" "}
            {t.nativesDesc}
          </p>
        </div>

        <div className="flex items-center gap-1.5">
          <Chip
            active={tab === "search"}
            onClick={() => setTab("search")}
            className="inline-flex items-center gap-1.5"
          >
            <Search className="size-3.5 shrink-0" />
            {t.tabSearch}
          </Chip>
          <Chip
            active={tab === "diffs"}
            onClick={() => setTab("diffs")}
            className="inline-flex items-center gap-1.5"
          >
            <GitCompare className="size-3.5 shrink-0" />
            {t.tabDiffs} ({diffs.length})
          </Chip>
        </div>
      </div>

      {tab === "search" ? (
        <div className="mt-4 space-y-3">
          <Shell>
            <div className="flex items-center gap-2.5 px-3.5 py-2.5">
              <Search className="size-4 shrink-0 text-muted-foreground-subtle" />
              <input
                ref={inputRef}
                type="text"
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                placeholder={t.searchPlaceholder}
                className="w-full bg-transparent font-mono text-xs text-foreground placeholder:text-muted-foreground-subtle focus:outline-none sm:text-sm"
              />
              {loading && <Spinner size="sm" />}
            </div>
            <ShellBar className="flex flex-wrap items-center justify-between gap-2 px-3 py-2">
              <div className="flex flex-wrap items-center gap-1.5">
                {PRESETS.map((preset) => (
                  <button
                    key={preset}
                    type="button"
                    onClick={() => setQuery(preset)}
                    className={`rounded-md border px-2 py-0.5 font-mono text-[11px] transition-colors ${
                      query.toUpperCase() === preset
                        ? "border-primary-700 bg-primary-950/70 text-primary-200"
                        : "border-border bg-secondary-900/70 text-muted-foreground hover:border-secondary-600 hover:text-foreground"
                    }`}
                  >
                    {preset}
                  </button>
                ))}
              </div>
              <span className="hidden font-mono text-[11px] text-muted-foreground-subtle md:inline">
                {t.searchHint}
              </span>
            </ShellBar>
          </Shell>

          {results.length === 0 && !loading ? (
            <div className="rounded-xl border border-dashed border-border bg-background/40 px-4 py-8 text-center text-xs text-muted-foreground">
              {t.noNativeResults}
            </div>
          ) : (
            <div className="grid grid-cols-1 gap-2 lg:grid-cols-2">
              {results.map((entry) => {
                const key = `${entry.namespace}:${entry.hash}`;
                const sig = buildSignature(entry);
                const isCopied = copiedKey === key;
                return (
                  <div
                    key={key}
                    className="group flex flex-col gap-1.5 rounded-xl border border-border/80 bg-terminal/85 p-3 text-left transition-colors hover:border-primary-800 hover:bg-secondary-900/80"
                  >
                    <div className="flex items-center justify-between gap-2">
                      <div className="flex min-w-0 items-center gap-2">
                        <Badge variant="primary">{entry.namespace}</Badge>
                        {entry.api_set && (
                          <Badge variant="neutral">{entry.api_set}</Badge>
                        )}
                        <span className="truncate font-mono text-[11px] text-muted-foreground-subtle">
                          {entry.hash}
                        </span>
                      </div>
                      <div className="flex shrink-0 items-center gap-2">
                        <button
                          type="button"
                          onClick={() => copySignature(key, sig)}
                          className="inline-flex items-center gap-1 font-mono text-[11px] text-muted-foreground-subtle hover:text-primary-300"
                        >
                          {isCopied ? (
                            <>
                              <Check className="size-3 text-success-400" />
                              <span className="text-success-300">
                                {t.copied}
                              </span>
                            </>
                          ) : (
                            <Copy className="size-3" />
                          )}
                        </button>
                        <Link
                          href={`/natives/${encodeURIComponent(entry.namespace)}/${encodeURIComponent(entry.hash)}`}
                          className="inline-flex items-center gap-0.5 rounded border border-border px-1.5 py-0.5 font-mono text-[10px] text-muted-foreground hover:border-primary-700 hover:text-primary-300"
                        >
                          <span>{t.detailsLink}</span>
                          <ArrowUpRight className="size-2.5" />
                        </Link>
                      </div>
                    </div>
                    <Link
                      href={`/natives/${encodeURIComponent(entry.namespace)}/${encodeURIComponent(entry.hash)}`}
                      className="block truncate font-mono text-xs text-foreground hover:text-primary-200"
                    >
                      {sig}
                    </Link>
                  </div>
                );
              })}
            </div>
          )}
        </div>
      ) : (
        <div className="mt-4">
          {diffs.length === 0 ? (
            <div className="rounded-xl border border-dashed border-border bg-background/40 px-4 py-8 text-center text-xs text-muted-foreground">
              {t.nativeDiffsEmpty}
            </div>
          ) : (
            <div className="space-y-2">
              {diffs.map((diff) => (
                <div
                  key={`${diff.snapshot_id}-${diff.namespace}-${diff.hash}-${diff.kind}`}
                  className="rounded-xl border border-border/80 bg-terminal/85 p-3"
                >
                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <div className="flex items-center gap-2">
                      <Badge variant={diffVariant(diff.kind)}>
                        {diff.kind}
                      </Badge>
                      <span className="font-mono text-xs font-medium text-foreground">
                        {diff.namespace}::
                        {diff.new_name ?? diff.old_name ?? diff.hash}
                      </span>
                    </div>
                    <span className="font-mono text-[11px] text-muted-foreground-subtle">
                      {diff.source} · {diff.hash}
                    </span>
                  </div>
                  {diff.old_signature && (
                    <code className="mt-1.5 block truncate font-mono text-[11px] text-danger-300">
                      - {diff.old_signature}
                    </code>
                  )}
                  {diff.new_signature && (
                    <code className="mt-0.5 block truncate font-mono text-[11px] text-success-300">
                      + {diff.new_signature}
                    </code>
                  )}
                </div>
              ))}
            </div>
          )}
        </div>
      )}
    </section>
  );
}
