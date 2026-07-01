import {
  ChevronDown,
  Download,
  Expand,
  Focus,
  LayoutGrid,
  Maximize2,
  Minimize2,
  Redo2,
  RotateCcw,
  Undo2,
  ZoomIn,
  ZoomOut,
} from "lucide-react";

import { useReactFlow } from "@xyflow/react";

import { cn } from "@/lib/utils";
import { useGraphStore, type LayoutKind, type GraphViewMode } from "@/stores/graphStore";

import { layoutKindLabel } from "../layouts/layoutPipeline";
import { useGraphExport } from "../hooks/useGraphExport";
import { useGraphHistory } from "../hooks/useGraphHistory";
import { useGraphCamera } from "../engine/GraphCamera";
import type { GraphPayload } from "../utils/graphTransform";

import { GraphDepthControl, depthPresetToApi } from "./GraphDepthControl";
import type { DepthPreset } from "@/stores/graphStore";
import { GraphSearch } from "./GraphSearch";

interface GraphToolbarProps {
  data?: GraphPayload;
  depth: DepthPreset;
  onDepthChange: (d: DepthPreset) => void;
  onSelectNode: (id: string, kind: string, name: string) => void;
  onFocusNode: (id: string) => void;
  totalNodeCount?: number;
  compact?: boolean;
  className?: string;
}

const LAYOUTS: LayoutKind[] = ["swimlane", "vertical", "horizontal", "radial", "force"];

export function GraphToolbar({
  data,
  depth,
  onDepthChange,
  onSelectNode,
  onFocusNode,
  totalNodeCount,
  compact = false,
  className,
}: GraphToolbarProps) {
  const layoutKind = useGraphStore((s) => s.layoutKind);
  const setLayoutKind = useGraphStore((s) => s.setLayoutKind);
  const viewMode = useGraphStore((s) => s.viewMode);
  const setViewMode = useGraphStore((s) => s.setViewMode);
  const fullscreen = useGraphStore((s) => s.fullscreen);
  const setFullscreen = useGraphStore((s) => s.setFullscreen);
  const toggleLegend = useGraphStore((s) => s.toggleLegend);
  const toggleMinimap = useGraphStore((s) => s.toggleMinimap);
  const showLegend = useGraphStore((s) => s.showLegend);
  const showMinimap = useGraphStore((s) => s.showMinimap);
  const resetViewStore = useGraphStore((s) => s.resetView);
  const clearPinnedNodes = useGraphStore((s) => s.clearPinnedNodes);

  const { zoomIn, zoomOut } = useReactFlow();
  const { fitGraph, centerGraph, resetView } = useGraphCamera();
  const { exportJson, exportPng, exportSvg } = useGraphExport(data);
  const { undo, redo, snapshot } = useGraphHistory();

  const handleSearchSelect = (id: string, kind: string, name: string) => {
    onSelectNode(id, kind, name);
    onFocusNode(id);
  };

  const visibleCount = data?.nodes.length ?? 0;
  const totalCount = totalNodeCount ?? visibleCount;

  function handleViewModeChange(mode: GraphViewMode) {
    if (mode === viewMode) return;
    snapshot();
    setViewMode(mode);
  }

  return (
    <div
      className={cn(
        "graph-toolbar glass-panel absolute left-1/2 top-3 z-20 flex -translate-x-1/2 flex-wrap items-center gap-1.5 rounded-2xl px-2 py-1.5 shadow-elevation-3",
        compact && "top-2 scale-90",
        className,
      )}
    >
      <div className="flex rounded-lg border border-overlay-strong bg-overlay-subtle p-0.5">
        <button
          type="button"
          title="Guide view — high-level relationships for learning"
          onClick={() => handleViewModeChange("guide")}
          className={cn(
            "rounded-md px-2.5 py-1 text-[10px] font-semibold transition-colors",
            viewMode === "guide"
              ? "bg-interactive-muted text-interactive ring-1 ring-interactive/30"
              : "text-cx-muted hover:text-cx-text",
          )}
        >
          Guide
        </button>
        <button
          type="button"
          title="Expert view — full dependency graph"
          onClick={() => handleViewModeChange("expert")}
          className={cn(
            "rounded-md px-2.5 py-1 text-[10px] font-semibold transition-colors",
            viewMode === "expert"
              ? "bg-overlay-muted text-cx-text ring-1 ring-overlay-strong"
              : "text-cx-muted hover:text-cx-text",
          )}
        >
          Expert
        </button>
      </div>

      {viewMode === "guide" && totalCount > visibleCount && (
        <span
          className="hidden max-w-[220px] truncate rounded-lg border border-interactive/20 bg-interactive-muted px-2 py-1 text-[10px] text-interactive sm:inline"
          title="Switch to Expert view for the complete graph"
        >
          {visibleCount} of {totalCount} on graph
        </span>
      )}

      <div className="mx-0.5 h-5 w-px bg-overlay-muted" />
      {!compact && (
        <>
          <GraphSearch data={data} onSelectNode={handleSearchSelect} />
          <div className="mx-0.5 h-5 w-px bg-overlay-muted" />
        </>
      )}

      <button
        type="button"
        title={fullscreen ? "Exit fullscreen" : "Expand fullscreen"}
        onClick={() => setFullscreen(!fullscreen)}
        className="graph-toolbar-btn"
      >
        {fullscreen ? <Minimize2 size={14} /> : <Expand size={14} />}
      </button>

      {viewMode === "guide" ? (
        <span
          className="rounded-lg border border-interactive/20 bg-interactive-muted px-2.5 py-1.5 text-[10px] font-medium text-interactive"
          title="Guide view shows direct connections only"
        >
          Direct connections
        </span>
      ) : (
        <GraphDepthControl value={depth} onChange={onDepthChange} />
      )}

      <div className="relative">
        <select
          value={layoutKind}
          onChange={(e) => {
            snapshot();
            setLayoutKind(e.target.value as LayoutKind);
          }}
          className="graph-toolbar-select appearance-none rounded-lg border border-overlay-strong bg-overlay-subtle py-1 pl-2 pr-6 text-[10px] text-cx-text outline-none"
        >
          {LAYOUTS.map((l) => (
            <option key={l} value={l}>
              {layoutKindLabel(l)}
            </option>
          ))}
        </select>
        <ChevronDown size={12} className="pointer-events-none absolute right-1.5 top-1/2 -translate-y-1/2 text-cx-muted" />
      </div>

      <div className="mx-0.5 h-5 w-px bg-overlay-muted" />

      <button type="button" title="Zoom in" onClick={() => zoomIn({ duration: 200 })} className="graph-toolbar-btn">
        <ZoomIn size={14} />
      </button>
      <button type="button" title="Zoom out" onClick={() => zoomOut({ duration: 200 })} className="graph-toolbar-btn">
        <ZoomOut size={14} />
      </button>
      <button type="button" title="Fit to screen" onClick={() => fitGraph()} className="graph-toolbar-btn">
        <Maximize2 size={14} />
      </button>
      <button type="button" title="Center graph" onClick={() => centerGraph()} className="graph-toolbar-btn">
        <Focus size={14} />
      </button>
      <button
        type="button"
        title="Auto layout"
        onClick={() => setLayoutKind(layoutKind)}
        className="graph-toolbar-btn"
      >
        <LayoutGrid size={14} />
      </button>

      <div className="mx-0.5 h-5 w-px bg-overlay-muted" />

      <button
        type="button"
        title="Toggle legend"
        onClick={toggleLegend}
        className={cn("graph-toolbar-btn text-[10px] px-2", showLegend && "text-cx-text")}
      >
        Legend
      </button>
      <button
        type="button"
        title="Toggle minimap"
        onClick={toggleMinimap}
        className={cn("graph-toolbar-btn text-[10px] px-2", showMinimap && "text-cx-text")}
      >
        Map
      </button>

      <div className="mx-0.5 h-5 w-px bg-overlay-muted" />

      <button type="button" title="Undo" onClick={undo} className="graph-toolbar-btn">
        <Undo2 size={14} />
      </button>
      <button type="button" title="Redo" onClick={redo} className="graph-toolbar-btn">
        <Redo2 size={14} />
      </button>
      <button
        type="button"
        title="Reset view"
        onClick={() => {
          clearPinnedNodes();
          resetView();
          resetViewStore();
        }}
        className="graph-toolbar-btn"
      >
        <RotateCcw size={14} />
      </button>

      <div className="relative group">
        <button type="button" title="Export" className="graph-toolbar-btn">
          <Download size={14} />
        </button>
        <div className="absolute right-0 top-full mt-1 hidden min-w-[120px] rounded-lg border border-overlay-strong bg-surface-card py-1 shadow-elevation-3 group-hover:block group-focus-within:block">
          <button type="button" className="block w-full px-3 py-1.5 text-left text-[10px] hover:bg-overlay-subtle" onClick={() => exportJson()}>
            Export JSON
          </button>
          <button type="button" className="block w-full px-3 py-1.5 text-left text-[10px] hover:bg-overlay-subtle" onClick={() => void exportPng()}>
            Export PNG
          </button>
          <button type="button" className="block w-full px-3 py-1.5 text-left text-[10px] hover:bg-overlay-subtle" onClick={() => exportSvg()}>
            Export SVG
          </button>
        </div>
      </div>
    </div>
  );
}

export { depthPresetToApi };
