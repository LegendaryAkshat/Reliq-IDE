import { useMemo, useRef, useState } from "react";

import type { JclFlowGraph, ViewerUsedByEntry } from "@/api/client";
import { UsedByPanel } from "@/components/UsedByPanel";
import { FlowRelatedFilesPanel, FlowSummaryBanner } from "@/design-system/graph/shared";

import { JclFlowEngine } from "./JclFlowEngine";
import { JclFlowFullscreen } from "./JclFlowFullscreen";
import { JclFlowToolbar } from "./JclFlowToolbar";
import { DEFAULT_JCL_FILTERS, type JclFlowFilters } from "./types";

interface JclFlowViewProps {
  graph: JclFlowGraph;
  summaryHtml?: string | null;
  jobName?: string;
  variant?: "job" | "procedure";
  usedBy?: ViewerUsedByEntry[];
  onNavigateToLine?: (line: number) => void;
  onOpenRelatedFile?: (externalKey: string, label?: string) => void;
  onOpenRelatedPath?: (path: string, name: string) => void;
}

export function JclFlowView({
  graph,
  summaryHtml,
  jobName,
  variant = "job",
  usedBy = [],
  onNavigateToLine,
  onOpenRelatedFile,
  onOpenRelatedPath,
}: JclFlowViewProps) {
  const [filters] = useState<JclFlowFilters>(DEFAULT_JCL_FILTERS);
  const [fullscreenOpen, setFullscreenOpen] = useState(false);
  const resetLayoutRef = useRef<(() => void) | null>(null);

  const summary = summaryHtml ?? graph.summaryHtml;
  const visibleCounts = useMemo(
    () => ({ nodes: graph.nodes.length, edges: graph.edges.filter((e) => e.role !== "group").length }),
    [graph],
  );

  return (
    <div className="relative flex h-full w-full flex-col bg-surface-workspace">
      <FlowSummaryBanner summaryHtml={summary} />
      {variant === "procedure" && (
        <div className="shrink-0 border-b border-overlay px-4 py-3">
          <UsedByPanel
            title="Used by JCL jobs"
            emptyLabel="No JCL jobs reference this procedure in the indexed codebase."
            entries={usedBy}
            onOpenFile={(path, name) => onOpenRelatedPath?.(path, name)}
            className="border-0 bg-transparent p-0"
          />
        </div>
      )}
      <div className="flex min-h-0 flex-1">
        <FlowRelatedFilesPanel
          related={graph.related}
          onOpenFile={(path, name) => onOpenRelatedPath?.(path, name)}
        />
        <div className="flex min-w-0 flex-1 flex-col">
          <JclFlowEngine
            graph={graph}
            filters={filters}
            onNodeNavigate={onNavigateToLine}
            onOpenRelated={onOpenRelatedFile}
            showMinimap
            showLegend
            onResetLayoutRef={(fn) => {
              resetLayoutRef.current = fn;
            }}
            renderToolbar={({ resetLayout, toggleSections, showSections }) => (
              <JclFlowToolbar
                graph={graph}
                jobName={jobName}
                variant={variant}
                nodeCount={visibleCounts.nodes}
                edgeCount={visibleCounts.edges}
                showSections={showSections}
                onToggleSections={toggleSections}
                onResetLayout={resetLayout}
                onPopOut={() => setFullscreenOpen(true)}
              />
            )}
          />
          <div className="glass-panel absolute bottom-3 right-3 z-10 rounded-xl px-3 py-1.5 text-[10px] text-cx-muted shadow-elevation-2">
            Click node to jump to source · Double-click external entity to open related file · Use − to collapse
          </div>
        </div>
      </div>
      <JclFlowFullscreen
        open={fullscreenOpen}
        onClose={() => setFullscreenOpen(false)}
        graph={graph}
        filters={filters}
        jobName={jobName}
        onNodeNavigate={onNavigateToLine}
        onOpenRelated={onOpenRelatedFile}
      />
    </div>
  );
}

export { JclFlowView as default };
