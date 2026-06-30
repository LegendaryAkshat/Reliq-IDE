import { useRef, useState } from "react";

import type { CobolFlowGraph } from "@/api/client";

import { CobolFlowEngine } from "./CobolFlowEngine";
import { CobolFlowFullscreen } from "./CobolFlowFullscreen";
import { CobolFlowSidebar } from "./CobolFlowSidebar";
import { CobolFlowToolbar } from "./CobolFlowToolbar";
import { DEFAULT_COBOL_FILTERS, type CobolFlowFilters } from "./types";

interface CobolFlowViewProps {
  graph: CobolFlowGraph;
  programName?: string;
  onNavigateToLine?: (line: number) => void;
}

export function CobolFlowView({ graph, programName, onNavigateToLine }: CobolFlowViewProps) {
  const [filters, setFilters] = useState<CobolFlowFilters>(DEFAULT_COBOL_FILTERS);
  const [fullscreenOpen, setFullscreenOpen] = useState(false);
  const resetLayoutRef = useRef<(() => void) | null>(null);

  return (
    <div className="relative flex h-full w-full bg-surface-workspace">
      <CobolFlowSidebar filters={filters} onChange={setFilters} divInfo={graph.divInfo as Record<string, unknown>} />

      <div className="flex min-w-0 flex-1 flex-col">
        <CobolFlowEngine
          graph={graph}
          filters={filters}
          onNodeNavigate={onNavigateToLine}
          showMinimap
          showLegend
          onResetLayoutRef={(fn) => {
            resetLayoutRef.current = fn;
          }}
          renderToolbar={({ resetLayout }) => (
            <CobolFlowToolbar
              graph={graph}
              programName={programName}
              onResetLayout={resetLayout}
              onPopOut={() => setFullscreenOpen(true)}
            />
          )}
        />

        <div className="glass-panel absolute bottom-3 right-3 z-10 rounded-xl px-3 py-1.5 text-[10px] text-cx-muted shadow-elevation-2">
          Drag nodes to rearrange · Click to jump to source · Pop out for fullscreen
        </div>
      </div>

      <CobolFlowFullscreen
        open={fullscreenOpen}
        onClose={() => setFullscreenOpen(false)}
        graph={graph}
        filters={filters}
        programName={programName}
        onNodeNavigate={onNavigateToLine}
      />
    </div>
  );
}

export { CobolFlowView as default };
