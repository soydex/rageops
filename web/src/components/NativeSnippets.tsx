"use client";

import { Check, Copy } from "lucide-react";
import { useState } from "react";
import { Chip } from "@/components/ui/primitives";
import type { NativeEntry } from "@/lib/types";

interface NativeSnippetsProps {
  entry: NativeEntry;
}

function toPascalCase(screaming: string): string {
  return screaming
    .toLowerCase()
    .split("_")
    .filter(Boolean)
    .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
    .join("");
}

function buildSnippets(
  entry: NativeEntry,
): Record<"lua" | "ts" | "cs", string> {
  const pascal = toPascalCase(entry.name);
  const argNames = entry.params.map((p) => p.name).join(", ");
  const tsArgs = entry.params
    .map((p) => `${p.name}: ${mapTsType(p.type)}`)
    .join(", ");
  const csArgs = entry.params
    .map((p) => `${mapCsType(p.type)} ${p.name}`)
    .join(", ");
  const hasReturn = entry.return_type.toLowerCase() !== "void";

  const lua = hasReturn
    ? `local result = ${pascal}(${argNames})`
    : `${pascal}(${argNames})`;

  const ts = hasReturn
    ? `const result = ${pascal}(${argNames});\n// (${tsArgs}) => ${mapTsType(entry.return_type)}`
    : `${pascal}(${argNames});\n// (${tsArgs}) => void`;

  const cs = hasReturn
    ? `var result = API.${pascal}(${argNames});\n// ${mapCsType(entry.return_type)} ${pascal}(${csArgs})`
    : `API.${pascal}(${argNames});\n// void ${pascal}(${csArgs})`;

  return { lua, ts, cs };
}

function mapTsType(raw: string): string {
  const t = raw.toLowerCase();
  if (t.includes("char") || t.includes("string")) return "string";
  if (t.includes("bool")) return "boolean";
  if (
    t.includes("int") ||
    t.includes("float") ||
    t.includes("hash") ||
    t.includes("entity") ||
    t.includes("ped") ||
    t.includes("vehicle") ||
    t.includes("player")
  ) {
    return "number";
  }
  if (t.includes("vector3")) return "number[]";
  return "unknown";
}

function mapCsType(raw: string): string {
  const t = raw.toLowerCase();
  if (t.includes("char") || t.includes("string")) return "string";
  if (t.includes("bool")) return "bool";
  if (t.includes("float")) return "float";
  if (
    t.includes("int") ||
    t.includes("entity") ||
    t.includes("ped") ||
    t.includes("vehicle") ||
    t.includes("player")
  ) {
    return "int";
  }
  if (t.includes("hash")) return "uint";
  if (t.includes("vector3")) return "Vector3";
  return "object";
}

export function NativeSnippets({ entry }: NativeSnippetsProps) {
  const [lang, setLang] = useState<"lua" | "ts" | "cs">("lua");
  const [copied, setCopied] = useState(false);
  const snippets = buildSnippets(entry);
  const code = snippets[lang];

  const onCopy = async () => {
    try {
      await navigator.clipboard.writeText(code);
      setCopied(true);
      setTimeout(() => setCopied(false), 1500);
    } catch {}
  };

  return (
    <div className="rounded-xl border border-border bg-terminal/90 p-4">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex items-center gap-1.5">
          <Chip active={lang === "lua"} onClick={() => setLang("lua")}>
            Lua
          </Chip>
          <Chip active={lang === "ts"} onClick={() => setLang("ts")}>
            TypeScript / JS
          </Chip>
          <Chip active={lang === "cs"} onClick={() => setLang("cs")}>
            C# (.NET 10)
          </Chip>
        </div>

        <button
          type="button"
          onClick={onCopy}
          className="inline-flex items-center gap-1.5 rounded-lg border border-border bg-card/80 px-2.5 py-1 font-mono text-[11px] text-muted-foreground transition-colors hover:border-primary-700 hover:text-foreground"
        >
          {copied ? (
            <>
              <Check className="size-3.5 text-success-400" />
              <span className="text-success-300">Copié</span>
            </>
          ) : (
            <>
              <Copy className="size-3.5" />
              <span>Copier</span>
            </>
          )}
        </button>
      </div>

      <pre className="mt-3 overflow-x-auto font-mono text-xs leading-relaxed text-foreground">
        <code>{code}</code>
      </pre>
    </div>
  );
}
