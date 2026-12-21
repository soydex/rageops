import { ArrowLeft, Code2, GitCompare } from "lucide-react";
import type { Metadata } from "next";
import Link from "next/link";
import { notFound } from "next/navigation";
import { NativeSnippets } from "@/components/NativeSnippets";
import { Badge, GlowCard } from "@/components/ui/primitives";
import { fetchNativeDetail, publicSiteUrl } from "@/lib/radar";

export const dynamic = "force-dynamic";

interface PageProps {
  params: Promise<{ namespace: string; hash: string }>;
}

export async function generateMetadata({
  params,
}: PageProps): Promise<Metadata> {
  const { namespace, hash } = await params;
  const detail = await fetchNativeDetail(namespace, hash);
  if (!detail) {
    return { title: "Native introuvable — rageops Radar" };
  }
  const { entry } = detail;
  const args = entry.params.map((p) => `${p.type} ${p.name}`).join(", ");
  const sig = `${entry.name}(${args}) -> ${entry.return_type}`;
  const canonical = `${publicSiteUrl()}/natives/${encodeURIComponent(entry.namespace)}/${encodeURIComponent(entry.hash)}`;
  return {
    title: `${entry.name} (${entry.namespace}) — rageops Radar`,
    description:
      entry.description?.slice(0, 155) ||
      `Documentation, signature (${sig}) et historique de diffs pour la native Cfx.re / RAGE ${entry.namespace}::${entry.name} (${entry.hash}).`,
    alternates: { canonical },
    openGraph: {
      title: `${entry.namespace}::${entry.name} — rageops Radar`,
      description: sig,
      url: canonical,
      type: "article",
    },
  };
}

export default async function NativeDetailPage({ params }: PageProps) {
  const { namespace, hash } = await params;
  const detail = await fetchNativeDetail(namespace, hash);
  if (!detail) {
    notFound();
  }

  const { entry, diffs, related } = detail;
  const args = entry.params.map((p) => `${p.type} ${p.name}`).join(", ");
  const signature = `${entry.name}(${args}) -> ${entry.return_type}`;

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
        <span className="font-mono text-xs text-muted-foreground-subtle">
          {entry.namespace} / {entry.hash}
        </span>
      </div>

      <GlowCard sheen className="space-y-4">
        <div className="flex flex-wrap items-center gap-2">
          <Badge variant="primary">{entry.namespace}</Badge>
          {entry.api_set && <Badge variant="info">{entry.api_set}</Badge>}
          <Badge variant="neutral">{entry.hash}</Badge>
        </div>

        <h1 className="break-all font-mono text-xl font-bold tracking-tight text-foreground sm:text-2xl">
          {entry.name}
        </h1>

        <div className="rounded-xl border border-border/80 bg-terminal/90 px-3.5 py-2.5">
          <code className="block overflow-x-auto font-mono text-xs text-primary-200 sm:text-sm">
            {signature}
          </code>
        </div>

        {entry.description && (
          <p className="whitespace-pre-line text-sm leading-relaxed text-muted-foreground">
            {entry.description}
          </p>
        )}
      </GlowCard>

      <section className="space-y-3">
        <div className="flex items-center gap-2">
          <Code2 className="size-4 text-primary-400" />
          <h2 className="text-sm font-semibold text-foreground">
            Exemples d&apos;appel (Lua · TypeScript · C# .NET 10)
          </h2>
        </div>
        <NativeSnippets entry={entry} />
      </section>

      <section className="rounded-2xl border border-border bg-card/65 p-5">
        <h2 className="text-sm font-semibold text-foreground">
          Paramètres & Valeur de retour
        </h2>
        <div className="mt-3 overflow-x-auto">
          <table className="w-full text-left font-mono text-xs">
            <thead>
              <tr className="border-b border-border text-muted-foreground-subtle">
                <th className="pb-2 pr-4">Paramètre</th>
                <th className="pb-2">Type</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-border/60">
              {entry.params.length === 0 ? (
                <tr>
                  <td colSpan={2} className="py-3 text-muted-foreground-subtle">
                    Aucun paramètre
                  </td>
                </tr>
              ) : (
                entry.params.map((p) => (
                  <tr key={`${p.name}-${p.type}`}>
                    <td className="py-2 pr-4 text-foreground">{p.name}</td>
                    <td className="py-2 text-primary-300">{p.type}</td>
                  </tr>
                ))
              )}
              <tr className="bg-background/40">
                <td className="py-2 pr-4 font-semibold text-muted-foreground">
                  return
                </td>
                <td className="py-2 font-semibold text-success-300">
                  {entry.return_type}
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </section>

      <section className="rounded-2xl border border-border bg-card/65 p-5">
        <div className="flex items-center gap-2">
          <GitCompare className="size-4 text-primary-400" />
          <h2 className="text-sm font-semibold text-foreground">
            Historique des changements détectés ({diffs.length})
          </h2>
        </div>
        {diffs.length === 0 ? (
          <p className="mt-3 text-xs text-muted-foreground">
            Aucun changement de signature ou renommage enregistré depuis la
            baseline.
          </p>
        ) : (
          <div className="mt-3 space-y-2">
            {diffs.map((d) => (
              <div
                key={`${d.snapshot_id}-${d.kind}`}
                className="rounded-xl border border-border/80 bg-terminal/80 p-3 font-mono text-xs"
              >
                <div className="flex items-center justify-between gap-2">
                  <Badge variant="info">{d.kind}</Badge>
                  <span className="text-[11px] text-muted-foreground-subtle">
                    {d.detected_at}
                  </span>
                </div>
                {d.old_signature && (
                  <div className="mt-1.5 text-danger-300">
                    - {d.old_signature}
                  </div>
                )}
                {d.new_signature && (
                  <div className="mt-0.5 text-success-300">
                    + {d.new_signature}
                  </div>
                )}
              </div>
            ))}
          </div>
        )}
      </section>

      {related.length > 0 && (
        <section className="rounded-2xl border border-border bg-card/65 p-5">
          <h2 className="text-sm font-semibold text-foreground">
            Autres natives dans {entry.namespace}
          </h2>
          <div className="mt-3 grid grid-cols-1 gap-2 sm:grid-cols-2">
            {related.map((item) => (
              <Link
                key={`${item.namespace}-${item.hash}`}
                href={`/natives/${encodeURIComponent(item.namespace)}/${encodeURIComponent(item.hash)}`}
                className="flex items-center justify-between gap-2 rounded-xl border border-border/70 bg-background/60 px-3 py-2 font-mono text-xs text-foreground transition-colors hover:border-primary-700 hover:text-primary-300"
              >
                <span className="truncate">{item.name}</span>
                <span className="shrink-0 text-[10px] text-muted-foreground-subtle">
                  {item.hash}
                </span>
              </Link>
            ))}
          </div>
        </section>
      )}
    </div>
  );
}
