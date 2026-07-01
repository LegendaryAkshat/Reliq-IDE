import { useState } from "react";
import {
  ChevronDown,
  ChevronRight,
  X,
  ExternalLink,
  GitCommit,
  AlertTriangle,
  Box,
} from "lucide-react";

import type { SubgraphResponse } from "@/api/client";
import { AICard } from "@/design-system/AICard";
import { Button } from "@/design-system/Button";
import { StatusBadge } from "@/design-system/StatusBadge";
import { cn } from "@/lib/utils";
import { useGraphStore } from "@/stores/graphStore";

interface NodeInspectorProps {
  entity: { kind: string; name: string; id?: string } | null;
  data?: SubgraphResponse;
  onClose?: () => void;
  onOpenSource?: () => void;
  onRecenter?: (kind: string, name: string, id?: string) => void;
  className?: string;
}

function Section({
  title,
  defaultOpen = true,
  children,
}: {
  title: string;
  defaultOpen?: boolean;
  children: React.ReactNode;
}) {
  const [open, setOpen] = useState(defaultOpen);
  return (
    <div className="border-b border-overlay last:border-0">
      <button
        type="button"
        onClick={() => setOpen(!open)}
        className="flex w-full items-center gap-2 py-2 text-left text-[10px] font-semibold uppercase tracking-wider text-cx-muted hover:text-cx-text"
      >
        {open ? <ChevronDown size={12} /> : <ChevronRight size={12} />}
        {title}
      </button>
      {open && <div className="pb-3">{children}</div>}
    </div>
  );
}

export function NodeInspector({
  entity,
  data,
  onClose,
  onOpenSource,
  onRecenter,
  className,
}: NodeInspectorProps) {
  const selectedIds = useGraphStore((s) => s.selectedNodeIds);
  const viewMode = useGraphStore((s) => s.viewMode);
  const setViewMode = useGraphStore((s) => s.setViewMode);
  if (!entity && selectedIds.length === 0) return null;

  const node =
    data?.nodes.find((n) => n.id === entity?.id || n.name === entity?.name) ??
    data?.nodes.find((n) => n.id === selectedIds[0]);

  const displayName = node?.name ?? entity?.name ?? "—";
  const displayKind = node?.kind ?? entity?.kind ?? "—";

  const deps = (data?.edges ?? []).filter((e) => e.from === node?.id);
  const callers = (data?.edges ?? []).filter((e) => e.to === node?.id);
  const copybooks = (data?.nodes ?? []).filter((n) => n.kind === "copybook");
  const variables = (data?.nodes ?? []).filter((n) => n.kind === "variable");
  const hiddenGroups = (data?.groups ?? []).filter((g) => (g.hidden_count ?? 0) > 0);

  return (
    <div
      className={cn(
        "node-inspector glass-panel absolute right-4 top-16 z-30 flex max-h-[calc(100%-5rem)] w-80 flex-col overflow-hidden rounded-2xl shadow-elevation-4 animate-slide-up",
        className,
      )}
    >
      <div className="flex items-center justify-between border-b border-overlay px-4 py-3">
        <div className="flex items-center gap-2 min-w-0">
          <Box size={14} className="shrink-0 text-cx-muted" />
          <div className="min-w-0">
            <div className="truncate font-mono text-sm font-medium text-cx-text">{displayName}</div>
            <div className="text-[10px] uppercase text-cx-muted">{displayKind}</div>
          </div>
        </div>
        <button type="button" onClick={onClose} className="rounded-lg p-1 text-cx-muted hover:bg-overlay-subtle hover:text-cx-text">
          <X size={14} />
        </button>
      </div>

      <div className="flex-1 overflow-auto px-4">
        <Section title="Summary">
          <p className="text-xs text-cx-muted">
            {node?.dependency_count ?? 0} relationships
            {node?.health && (
              <span className="ml-2">
                <StatusBadge status={node.health} label={node.health} />
              </span>
            )}
          </p>
          {viewMode === "guide" && hiddenGroups.length > 0 && (
            <p className="mt-2 text-[10px] leading-relaxed text-cx-muted">
              {hiddenGroups.map((g) => (
                <span key={g.kind} className="block">
                  {g.hidden_count} {g.kind.replace(/_/g, " ")} hidden on graph — use Expert view to see all.
                </span>
              ))}
            </p>
          )}
        </Section>

        <Section title="Business Explanation">
          <AICard title="Context" confidence={85} className="!p-2">
            <p className="text-xs text-cx-muted">
              {displayKind} artifact in the estate dependency graph. Select Investigation for AI-generated business context.
            </p>
          </AICard>
        </Section>

        <Section title="What it uses" defaultOpen={deps.length > 0}>
          <ul className="max-h-32 space-y-0.5 overflow-auto font-mono text-[10px]">
            {deps.slice(0, 15).map((e, i) => (
              <li key={i} className="truncate text-cx-muted">
                {e.label} → {data?.nodes.find((n) => n.id === e.to)?.name ?? e.to}
              </li>
            ))}
            {!deps.length && <li className="text-cx-muted">No outgoing dependencies.</li>}
          </ul>
        </Section>

        <Section title="What uses it" defaultOpen={callers.length > 0}>
          <ul className="max-h-32 space-y-0.5 overflow-auto font-mono text-[10px]">
            {callers.slice(0, 15).map((e, i) => (
              <li key={i} className="truncate text-cx-muted">
                {data?.nodes.find((n) => n.id === e.from)?.name ?? e.from} → {e.label}
              </li>
            ))}
            {!callers.length && <li className="text-cx-muted">No incoming references.</li>}
          </ul>
        </Section>

        <Section title="Variables" defaultOpen={false}>
          <ul className="max-h-24 space-y-0.5 overflow-auto font-mono text-[10px]">
            {variables.slice(0, 10).map((v) => (
              <li key={v.id}>{v.name}</li>
            ))}
            {!variables.length && <li className="text-cx-muted">None in subgraph.</li>}
          </ul>
        </Section>

        <Section title="Copybooks" defaultOpen={false}>
          <ul className="max-h-24 space-y-0.5 overflow-auto font-mono text-[10px]">
            {copybooks.slice(0, 10).map((c) => (
              <li key={c.id}>{c.name}</li>
            ))}
            {!copybooks.length && <li className="text-cx-muted">None in subgraph.</li>}
          </ul>
        </Section>

        <Section title="Impact">
          <div className="flex items-start gap-2 text-xs text-cx-muted">
            <AlertTriangle size={14} className="shrink-0 text-cx-warning" />
            Changes may affect {(data?.nodes ?? []).length - 1} connected artifacts in current view.
          </div>
        </Section>

        <Section title="History" defaultOpen={!!node?.modified}>
          {node?.modified ? (
            <div className="flex items-center gap-2 text-xs text-cx-muted">
              <GitCommit size={12} />
              Modified {String(node.modified).slice(0, 10)}
            </div>
          ) : (
            <p className="text-xs text-cx-muted">No modification date available.</p>
          )}
        </Section>
      </div>

      <div className="space-y-1.5 border-t border-overlay p-3">
        {viewMode === "guide" && (
          <Button variant="secondary" size="sm" className="w-full justify-start" onClick={() => setViewMode("expert")}>
            Show full graph (Expert view)
          </Button>
        )}
        <Button variant="secondary" size="sm" className="w-full justify-start" onClick={onOpenSource}>
          <ExternalLink size={12} className="mr-2" />
          Open Source
        </Button>
        {node && onRecenter && (
          <Button
            variant="secondary"
            size="sm"
            className="w-full justify-start"
            onClick={() => onRecenter(node.kind, node.name, node.id)}
          >
            Re-center Graph
          </Button>
        )}
      </div>
    </div>
  );
}
