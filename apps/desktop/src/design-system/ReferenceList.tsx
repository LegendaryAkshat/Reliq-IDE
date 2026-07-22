import { Box, Database, FileCode, FileText } from "lucide-react";

import { SectionLabel } from "@/design-system/SectionLabel";
import { cn } from "@/lib/utils";

export interface ReferenceItem {
  id?: string;
  name: string;
  kind?: string;
  rel_type?: string;
  provenance?: string;
  source_file?: string;
  line?: number | null;
  source_method?: string;
}

function refKindIcon(kind: string) {
  const k = kind.toLowerCase();
  if (k.includes("table") || k.includes("db2") || k.includes("sql")) return Database;
  if (k.includes("copy") || k.includes("include")) return FileText;
  if (k.includes("program") || k.includes("cbl")) return FileCode;
  return Box;
}

interface ReferenceListProps {
  dependencies?: ReferenceItem[];
  dependents?: ReferenceItem[];
  dependenciesLabel?: string;
  dependentsLabel?: string;
  onSelect?: (item: ReferenceItem, direction: "dependency" | "dependent") => void;
  emptyMessage?: string;
  className?: string;
  /** When true, caps height for compact embeds (e.g. editor sidebar). */
  compact?: boolean;
}

export function ReferenceList({
  dependencies = [],
  dependents = [],
  dependenciesLabel = "Dependencies",
  dependentsLabel = "Dependents",
  onSelect,
  emptyMessage = "No references found.",
  className,
  compact = false,
}: ReferenceListProps) {
  const hasDeps = dependencies.length > 0;
  const hasUsers = dependents.length > 0;

  if (!hasDeps && !hasUsers) {
    return <p className="text-xs text-cx-muted">{emptyMessage}</p>;
  }

  return (
    <div
      className={cn(
        "space-y-3",
        compact ? "max-h-40 overflow-y-auto" : "",
        className,
      )}
    >
      {hasDeps && (
        <div>
          <SectionLabel className="mb-1.5">{dependenciesLabel}</SectionLabel>
          <ul className="space-y-0.5">
            {dependencies.map((d, i) => {
              const Icon = refKindIcon(String(d.kind ?? "program"));
              const label = String(d.name ?? d.id ?? "");
              return (
                <li key={`d-${d.id ?? label}-${i}`}>
                  <button
                    type="button"
                    className="flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left transition-colors hover:bg-overlay-subtle"
                    onClick={() => onSelect?.(d, "dependency")}
                  >
                    <Icon size={13} className="shrink-0 text-cx-muted" />
                    <span className="min-w-0 flex-1 truncate font-mono text-xs text-cx-text">{label}</span>
                    {d.rel_type && (
                      <span className="shrink-0 truncate rounded border border-overlay-strong bg-overlay-hover px-1.5 py-0.5 text-[9px] font-semibold uppercase tracking-wide text-cx-muted">
                        {d.rel_type}
                      </span>
                    )}
                    <span className="shrink-0 rounded border border-interactive/30 bg-interactive-muted px-1.5 py-0.5 text-[9px] font-semibold uppercase tracking-wide text-interactive">
                      dep →
                    </span>
                  </button>
                </li>
              );
            })}
          </ul>
        </div>
      )}
      {hasUsers && (
        <div>
          <SectionLabel className="mb-1.5">{dependentsLabel}</SectionLabel>
          <ul className="space-y-0.5">
            {dependents.map((d, i) => {
              const Icon = refKindIcon(String(d.kind ?? "program"));
              const label = String(d.name ?? d.id ?? "");
              return (
                <li key={`u-${d.id ?? label}-${i}`}>
                  <button
                    type="button"
                    className="flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left transition-colors hover:bg-overlay-subtle"
                    onClick={() => onSelect?.(d, "dependent")}
                  >
                    <Icon size={13} className="shrink-0 text-cx-muted" />
                    <span className="min-w-0 flex-1 truncate font-mono text-xs text-cx-text">{label}</span>
                    {d.rel_type && (
                      <span className="shrink-0 truncate rounded border border-overlay-strong bg-overlay-hover px-1.5 py-0.5 text-[9px] font-semibold uppercase tracking-wide text-cx-muted">
                        {d.rel_type}
                      </span>
                    )}
                    <span className="shrink-0 rounded border border-overlay-strong bg-overlay-hover px-1.5 py-0.5 text-[9px] font-semibold uppercase tracking-wide text-cx-muted">
                      used by ←
                    </span>
                  </button>
                </li>
              );
            })}
          </ul>
        </div>
      )}
    </div>
  );
}

export function mapImpactDependencies(
  deps: { to_id?: string; to_name: string; to_kind?: string; rel_type?: string }[] | undefined,
): ReferenceItem[] {
  return (deps ?? []).map((d) => ({
    id: d.to_id,
    name: d.to_name,
    kind: d.to_kind,
    rel_type: d.rel_type,
  }));
}

export function mapImpactDependents(
  deps: { from_id?: string; from_name: string; from_kind?: string; rel_type?: string }[] | undefined,
): ReferenceItem[] {
  return (deps ?? []).map((d) => ({
    id: d.from_id,
    name: d.from_name,
    kind: d.from_kind,
    rel_type: d.rel_type,
  }));
}

/** Parse display name from estate entity id (e.g. program:CARDDEMO → CARDDEMO). */
export function parseEntityNameFromId(id: string | undefined): string {
  if (!id) return "";
  const idx = id.indexOf(":");
  return idx >= 0 ? id.slice(idx + 1) : id;
}

/** Map file/references API rows (enriched or legacy edge shape) to ReferenceItem. */
export function mapFileReferenceRow(
  row: Record<string, unknown>,
  direction: "dependency" | "dependent",
): ReferenceItem {
  const outId = String(row.to_id ?? row.id ?? "");
  const inId = String(row.from_id ?? row.id ?? "");
  const id = direction === "dependency" ? outId : inId;
  const parsedName =
    parseEntityNameFromId(
      direction === "dependency" ? String(row.to_id ?? "") : String(row.from_id ?? ""),
    ) || parseEntityNameFromId(id);
  const name = String(
    row.name ?? (direction === "dependency" ? row.to_name : row.from_name) ?? parsedName ?? "",
  );
  const kind = String(
    row.kind ?? (direction === "dependency" ? row.to_kind : row.from_kind) ?? "program",
  );
  return {
    id: id || undefined,
    name,
    kind,
    rel_type: row.rel_type != null ? String(row.rel_type) : undefined,
  };
}
