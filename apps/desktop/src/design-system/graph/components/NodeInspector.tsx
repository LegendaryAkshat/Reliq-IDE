import { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import {
  ChevronDown,
  ChevronRight,
  X,
  ExternalLink,
  GitCommit,
  AlertTriangle,
  Box,
} from "lucide-react";

import { api, type SubgraphResponse } from "@/api/client";
import { AICard } from "@/design-system/AICard";
import { Button } from "@/design-system/Button";
import { GroupedReferenceList } from "@/design-system/GroupedReferenceList";
import { StatusChip } from "@/design-system/StatusChip";
import { groupKindLabel } from "@/design-system/graph/constants/guideViewKinds";
import {
  edgesForNode,
  edgesToReferences,
  findInspectorNode,
  healthLabel,
  localBusinessSummary,
} from "@/lib/nodeInspectorUtils";
import { cn } from "@/lib/utils";
import { useGraphStore } from "@/stores/graphStore";
import { useWorkspaceStore } from "@/stores/workspaceStore";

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
  const projectId = useWorkspaceStore((s) => s.projectId);
  const selectedIds = useGraphStore((s) => s.selectedNodeIds);
  const viewMode = useGraphStore((s) => s.viewMode);
  const setViewMode = useGraphStore((s) => s.setViewMode);

  const hasSelection = Boolean(entity) || selectedIds.length > 0;
  const node = findInspectorNode(data?.nodes, entity, selectedIds[0]);
  const displayName = node?.name ?? entity?.name ?? "—";
  const displayKind = node?.kind ?? entity?.kind ?? "—";

  const { data: intel } = useQuery({
    queryKey: ["program-intel", projectId, displayKind, displayName],
    queryFn: async () => {
      try {
        return await api.programIntelligence(projectId!, displayKind, displayName);
      } catch {
        const entityRes = await api.entity(projectId!, displayKind, displayName);
        return {
          fan_in: entityRes.dependents?.length,
          fan_out: entityRes.dependencies?.length,
          business_purpose: String(entityRes.entity?.description ?? entityRes.entity?.name ?? ""),
          technical_summary: String(entityRes.entity?.kind ?? displayKind),
        };
      }
    },
    enabled: hasSelection && !!projectId && !!displayName && displayName !== "—",
    staleTime: 60_000,
  });

  if (!hasSelection) return null;

  const nodeId = node?.id;

  const { outbound, inbound } = edgesForNode(nodeId, data?.edges);
  const dependencies = edgesToReferences(outbound, data?.nodes, "outbound");
  const dependents = edgesToReferences(inbound, data?.nodes, "inbound");
  const hiddenGroups = (data?.groups ?? []).filter((g) => (g.hidden_count ?? 0) > 0);

  const estateFanIn = typeof intel?.fan_in === "number" ? intel.fan_in : undefined;
  const estateFanOut = typeof intel?.fan_out === "number" ? intel.fan_out : undefined;
  const businessText =
    String(intel?.business_purpose ?? "").trim() ||
    localBusinessSummary(displayKind, displayName, dependencies, dependents);
  const technicalText = String(intel?.technical_summary ?? "").trim();
  const aiConfidence = typeof intel?.ai_confidence === "number" ? intel.ai_confidence : undefined;
  const viewConnections = dependencies.length + dependents.length;
  const directImpact = viewConnections;

  function handleReferenceSelect(item: { kind?: string; name: string; id?: string }) {
    if (!onRecenter) return;
    onRecenter(item.kind ?? "program", item.name, item.id);
  }

  return (
    <div
      className={cn(
        "node-inspector glass-panel absolute right-4 top-16 z-30 flex max-h-[calc(100%-5rem)] w-80 flex-col overflow-hidden rounded-2xl shadow-elevation-4 animate-slide-up",
        className,
      )}
    >
      <div className="flex items-center justify-between border-b border-overlay px-4 py-3">
        <div className="flex min-w-0 items-center gap-2">
          <Box size={14} className="shrink-0 text-cx-muted" />
          <div className="min-w-0">
            <div className="truncate font-mono text-sm font-medium text-cx-text">{displayName}</div>
            <div className="text-[10px] uppercase text-cx-muted">{displayKind.replace(/_/g, " ")}</div>
          </div>
        </div>
        <button type="button" onClick={onClose} className="rounded-lg p-1 text-cx-muted hover:bg-overlay-subtle hover:text-cx-text">
          <X size={14} />
        </button>
      </div>

      <div className="flex-1 overflow-auto px-4">
        <Section title="Summary">
          <div className="space-y-2 text-xs text-cx-muted">
            <p>
              <span className="font-medium text-cx-text">{dependencies.length}</span> uses ·{" "}
              <span className="font-medium text-cx-text">{dependents.length}</span> used by{" "}
              <span className="text-cx-muted">(this view)</span>
            </p>
            {estateFanIn != null && estateFanOut != null && (
              <p>
                Estate: <span className="font-medium text-cx-text">{estateFanOut}</span> fan-out ·{" "}
                <span className="font-medium text-cx-text">{estateFanIn}</span> fan-in
              </p>
            )}
            {node?.health && (
              <StatusChip status={node.health} label={healthLabel(node.health)} />
            )}
          </div>
          {viewMode === "guide" && hiddenGroups.length > 0 && (
            <p className="mt-2 text-[10px] leading-relaxed text-cx-muted">
              {hiddenGroups.map((g) => (
                <span key={g.kind} className="block">
                  {g.hidden_count} {groupKindLabel(g.kind)} hidden on graph — switch to Expert view to see all.
                </span>
              ))}
            </p>
          )}
        </Section>

        <Section title="Business Explanation">
          <AICard
            title="Context"
            confidence={aiConfidence}
            tools={intel?.indexed === false ? undefined : ["semantic"]}
            className="!p-2"
          >
            <p className="text-xs leading-relaxed text-cx-text">{businessText}</p>
            {technicalText && technicalText !== businessText && (
              <p className="mt-2 text-[11px] leading-relaxed text-cx-muted">{technicalText}</p>
            )}
          </AICard>
        </Section>

        <Section title="What it uses" defaultOpen={dependencies.length > 0}>
          <GroupedReferenceList
            dependencies={dependencies}
            dependenciesLabel="Outbound"
            emptyMessage="No outgoing dependencies in this view."
            onSelect={(item) => handleReferenceSelect(item)}
          />
        </Section>

        <Section title="What uses it" defaultOpen={dependents.length > 0}>
          <GroupedReferenceList
            dependents={dependents}
            dependentsLabel="Inbound"
            emptyMessage="No incoming references in this view."
            onSelect={(item) => handleReferenceSelect(item)}
          />
        </Section>

        <Section title="Impact">
          <div className="flex items-start gap-2 text-xs text-cx-muted">
            <AlertTriangle size={14} className="shrink-0 text-cx-warning" />
            <p>
              {directImpact > 0
                ? `Changes may affect ${directImpact} directly connected artifact${directImpact === 1 ? "" : "s"} in the current view.`
                : "No direct connections in the current view — impact may still exist elsewhere in the estate."}
              {estateFanIn != null && estateFanIn > 0 && (
                <span className="mt-1 block text-cx-muted">
                  {estateFanIn} artifact{estateFanIn === 1 ? "" : "s"} across the estate reference this {displayKind.replace(/_/g, " ")}.
                </span>
              )}
            </p>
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
