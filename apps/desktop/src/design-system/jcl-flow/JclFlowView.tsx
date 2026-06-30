import { useMemo, useRef, useState } from "react";

import type { JclFlowGraph } from "@/api/client";
import { FlowRelatedFilesPanel, FlowSummaryBanner } from "@/design-system/graph/shared";

import { JclFlowEngine } from "./JclFlowEngine";
import { JclFlowFullscreen } from "./JclFlowFullscreen";
import { JclFlowToolbar } from "./JclFlowToolbar";
import { DEFAULT_JCL_FILTERS, type JclFlowFilters } from "./types";

interface JclFlowViewProps {
  graph: JclFlowGraph;
  summaryHtml?: string | null;
  jobName?: string;
  onNavigateToLine?: (line: number) => void;
  onOpenRelatedFile?: (externalKey: string, label?: string) => void;
  onOpenRelatedPath?: (path: string, name: string) => void;
}

export function JclFlowView({
  graph,
  summaryHtml,
  jobName,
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
