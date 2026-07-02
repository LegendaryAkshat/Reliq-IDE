import { Download, Maximize2, Minus, Plus, RotateCcw } from "lucide-react";

import { useReactFlow } from "@xyflow/react";

import type { JclFlowGraph } from "@/api/client";

import { useJclFlowExport } from "./JclFlowEngine";

interface JclFlowToolbarProps {
  graph: JclFlowGraph;
  jobName?: string;
  variant?: "job" | "procedure";
  nodeCount: number;
  edgeCount: number;
  showSections: boolean;
  onToggleSections: () => void;
  onResetLayout?: () => void;
  onPopOut?: () => void;
}

export function JclFlowToolbar({
  graph,
  jobName,
  variant = "job",
  nodeCount,
  edgeCount,
  showSections,
  onToggleSections,
  onResetLayout,
  onPopOut,
}: JclFlowToolbarProps) {
  const { zoomIn, zoomOut, fitView } = useReactFlow();
  const { exportPng, exportJson } = useJclFlowExport(jobName);

  return (
    <div className="glass-panel flex shrink-0 flex-wrap items-center gap-1.5 border-b border-overlay px-3 py-2">
      <span className="graph-toolbar-label mr-2 text-[10px] font-semibold uppercase tracking-wider">
        {variant === "procedure" ? "Procedure Analysis" : "JCL Analysis"}
      </span>
      <span className="mr-2 text-[10px] text-cx-muted">
        {nodeCount} nodes · {edgeCount} edges
      </span>
      <button type="button" className="graph-toolbar-btn text-xs px-2" onClick={onToggleSections}>
        {showSections ? "Hide sections" : "Show sections"}
      </button>
      <div className="mx-1 h-4 w-px bg-overlay-muted" />
      <button type="button" className="graph-toolbar-btn" title="Zoom out" onClick={() => zoomOut({ duration: 200 })}>
        <Minus size={14} />
      </button>
      <button type="button" className="graph-toolbar-btn" title="Zoom in" onClick={() => zoomIn({ duration: 200 })}>
        <Plus size={14} />
      </button>
      <button
        type="button"
        className="graph-toolbar-btn text-xs px-2"
        title="Fit view"
        onClick={() => fitView({ padding: 0.12, duration: 300 })}
      >
        Fit
      </button>
      {onResetLayout && (
        <button type="button" className="graph-toolbar-btn text-xs px-2" title="Reset layout" onClick={onResetLayout}>
          <RotateCcw size={14} />
          <span className="ml-1">Reset</span>
        </button>
      )}
      <div className="mx-1 h-4 w-px bg-overlay-muted" />
      <button type="button" className="graph-toolbar-btn text-xs px-2" title="Export PNG" onClick={() => void exportPng()}>
        <Download size={14} />
        <span className="ml-1">PNG</span>
      </button>
      <button type="button" className="graph-toolbar-btn text-xs px-2" title="Export JSON" onClick={() => exportJson(graph)}>
        JSON
      </button>
      {onPopOut && (
        <>
          <div className="mx-1 h-4 w-px bg-overlay-muted" />
          <button
            type="button"
            className="graph-toolbar-btn flex items-center gap-1.5 border border-interactive/30 bg-interactive-muted px-2.5 text-interactive"
            title="Pop out fullscreen"
            onClick={onPopOut}
          >
            <Maximize2 size={14} />
            <span className="text-xs font-medium">Pop out</span>
          </button>
        </>
      )}
    </div>
  );
}
