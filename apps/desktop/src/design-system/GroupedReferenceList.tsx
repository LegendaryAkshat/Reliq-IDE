import { useMemo } from "react";
import { Box, Database, FileCode, FileText } from "lucide-react";

import { SectionLabel } from "@/design-system/SectionLabel";
import type { ReferenceItem } from "@/design-system/ReferenceList";
import { groupKindLabel } from "@/design-system/graph/constants/guideViewKinds";
import { cn } from "@/lib/utils";

function refKindIcon(kind: string) {
  const k = kind.toLowerCase();
  if (k.includes("table") || k.includes("db2") || k.includes("sql")) return Database;
  if (k.includes("copy") || k.includes("include")) return FileText;
  if (k.includes("program") || k.includes("cbl")) return FileCode;
  return Box;
}

function entityKindGroupLabel(kind: string): string {
  const k = kind.toLowerCase();
  const map: Record<string, string> = {
    copybook: "Copybooks",
    program: "Programs",
    called_program: "Programs",
    variable: "Variables",
    business_rule: "Business rules",
    jcl_job: "Batch jobs",
    jcl_proc: "Batch jobs",
    jcl_step: "JCL steps",
    file: "Files & datasets",
    dataset: "Files & datasets",
    data_file: "Files & datasets",
    table: "Database objects",
    paragraph: "Internal paragraphs",
    cics_transaction: "CICS transactions",
    cics_resource: "CICS resources",
  };
  return map[k] ?? groupKindLabel(k) ?? k.replace(/_/g, " ");
}

function groupItems(items: ReferenceItem[]): { kind: string; label: string; items: ReferenceItem[] }[] {
  const buckets = new Map<string, ReferenceItem[]>();
  for (const item of items) {
    const key = String(item.kind ?? "other").toLowerCase();
    const list = buckets.get(key) ?? [];
    list.push(item);
    buckets.set(key, list);
  }
  return [...buckets.entries()]
    .sort(([a], [b]) => entityKindGroupLabel(a).localeCompare(entityKindGroupLabel(b)))
    .map(([kind, groupItems]) => ({
      kind,
      label: entityKindGroupLabel(kind),
      items: groupItems.sort((a, b) => a.name.localeCompare(b.name)),
    }));
}

function ReferenceRows({
  items,
  direction,
  onSelect,
}: {
  items: ReferenceItem[];
  direction: "dependency" | "dependent";
  onSelect?: (item: ReferenceItem, direction: "dependency" | "dependent") => void;
}) {
  return (
    <ul className="space-y-0.5">
      {items.map((d, i) => {
        const Icon = refKindIcon(String(d.kind ?? "program"));
        const label = String(d.name ?? d.id ?? "");
        return (
          <li key={`${direction}-${d.id ?? label}-${i}`}>
            <button
              type="button"
              className="flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left transition-colors hover:bg-overlay-subtle"
              onClick={() => onSelect?.(d, direction)}
            >
              <Icon size={13} className="shrink-0 text-cx-muted" />
              <span className="min-w-0 flex-1 truncate font-mono text-xs text-cx-text">{label}</span>
              {d.rel_type && (
                <span className="shrink-0 truncate rounded border border-overlay-strong bg-overlay-hover px-1.5 py-0.5 text-[9px] font-semibold uppercase tracking-wide text-cx-muted">
                  {d.rel_type}
                </span>
              )}
              <span
                className={cn(
                  "shrink-0 rounded border px-1.5 py-0.5 text-[9px] font-semibold uppercase tracking-wide",
                  direction === "dependency"
                    ? "border-interactive/30 bg-interactive-muted text-interactive"
                    : "border-overlay-strong bg-overlay-hover text-cx-muted",
                )}
              >
                {direction === "dependency" ? "dep →" : "used by ←"}
              </span>
            </button>
          </li>
        );
      })}
    </ul>
  );
}

function GroupedSection({
  title,
  groups,
  direction,
  onSelect,
}: {
  title: string;
  groups: { kind: string; label: string; items: ReferenceItem[] }[];
  direction: "dependency" | "dependent";
  onSelect?: (item: ReferenceItem, direction: "dependency" | "dependent") => void;
}) {
  if (groups.length === 0) return null;
  const total = groups.reduce((sum, g) => sum + g.items.length, 0);
  return (
    <div>
      <SectionLabel className="mb-2">
        {title} ({total})
      </SectionLabel>
      <div className="space-y-3">
        {groups.map((g) => (
          <div key={g.kind}>
            <p className="mb-1 text-[10px] font-semibold uppercase tracking-wider text-cx-muted">
              {g.label} ({g.items.length})
            </p>
            <ReferenceRows items={g.items} direction={direction} onSelect={onSelect} />
          </div>
        ))}
      </div>
    </div>
  );
}

interface GroupedReferenceListProps {
  dependencies?: ReferenceItem[];
  dependents?: ReferenceItem[];
  dependenciesLabel?: string;
  dependentsLabel?: string;
  onSelect?: (item: ReferenceItem, direction: "dependency" | "dependent") => void;
  emptyMessage?: string;
  className?: string;
}

export function GroupedReferenceList({
  dependencies = [],
  dependents = [],
  dependenciesLabel = "What it uses",
  dependentsLabel = "What uses it",
  onSelect,
  emptyMessage = "No references found.",
  className,
}: GroupedReferenceListProps) {
  const depGroups = useMemo(() => groupItems(dependencies), [dependencies]);
  const userGroups = useMemo(() => groupItems(dependents), [dependents]);

  if (dependencies.length === 0 && dependents.length === 0) {
    return <p className="text-xs text-cx-muted">{emptyMessage}</p>;
  }

  return (
    <div className={cn("space-y-5", className)}>
      <GroupedSection
        title={dependenciesLabel}
        groups={depGroups}
        direction="dependency"
        onSelect={onSelect}
      />
      <GroupedSection
        title={dependentsLabel}
        groups={userGroups}
        direction="dependent"
        onSelect={onSelect}
      />
    </div>
  );
}
