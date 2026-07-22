import {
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
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/design-system/Select";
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
  rankedControls?: boolean;
  onGlobalExpand?: () => void;
  onCollapseToFocus?: () => void;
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
  rankedControls = false,
  onGlobalExpand,
  onCollapseToFocus,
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
        <button
          type="button"
          title="I/O lens — file and table read/write edges"
          onClick={() => handleViewModeChange("io")}
          className={cn(
            "rounded-md px-2.5 py-1 text-[10px] font-semibold transition-colors",
            viewMode === "io"
              ? "bg-overlay-muted text-cx-text ring-1 ring-overlay-strong"
              : "text-cx-muted hover:text-cx-text",
          )}
        >
          I/O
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

      {rankedControls ? (
        <>
          <button
            type="button"
            title="Expand one wave from visible nodes"
            onClick={() => onGlobalExpand?.()}
            className="rounded-lg border border-interactive/20 bg-interactive-muted px-2.5 py-1.5 text-[10px] font-medium text-interactive hover:bg-interactive/20"
          >
            Expand wave
          </button>
          <button
            type="button"
            title="Collapse to focus neighborhood"
            onClick={() => onCollapseToFocus?.()}
            className="rounded-lg border border-overlay-strong bg-overlay-subtle px-2.5 py-1.5 text-[10px] font-medium text-cx-muted hover:text-cx-text"
          >
            Collapse to focus
          </button>
        </>
      ) : viewMode === "guide" ? (
        <span
          className="rounded-lg border border-interactive/20 bg-interactive-muted px-2.5 py-1.5 text-[10px] font-medium text-interactive"
          title="Guide view shows direct connections only"
        >
          Direct connections
        </span>
      ) : (
        <GraphDepthControl value={depth} onChange={onDepthChange} />
      )}

      <Select
        value={layoutKind}
        onValueChange={(value) => {
          snapshot();
          setLayoutKind(value as LayoutKind);
        }}
      >
        <SelectTrigger
          size="sm"
          className="w-auto rounded-lg border-overlay-strong bg-overlay-subtle"
        >
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          {LAYOUTS.map((l) => (
            <SelectItem key={l} value={l}>
              {layoutKindLabel(l)}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>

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
