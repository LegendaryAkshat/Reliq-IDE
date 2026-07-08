import { createPortal } from "react-dom";
import { ArrowLeft, Download, Focus, LayoutGrid, Maximize2, RotateCcw } from "lucide-react";

import { useGraphStore, type DepthPreset } from "@/stores/graphStore";

import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/design-system/Select";

import { useGraphCamera } from "../engine/GraphCamera";
import { useGraphExport } from "../hooks/useGraphExport";
import type { GraphPayload } from "../utils/graphTransform";

import { GraphDepthControl } from "./GraphDepthControl";
import { GraphSearch } from "./GraphSearch";

interface GraphFullscreenProps {
  children: React.ReactNode;
  data?: GraphPayload;
  depth: DepthPreset;
  onDepthChange: (d: DepthPreset) => void;
  onBack: () => void;
  onSelectNode: (id: string, kind: string, name: string) => void;
  onFocusNode: (id: string) => void;
}

function FullscreenToolbar({
  data,
  depth,
  onDepthChange,
  onBack,
  onSelectNode,
  onFocusNode,
}: Omit<GraphFullscreenProps, "children">) {
  const setFullscreen = useGraphStore((s) => s.setFullscreen);
  const toggleLegend = useGraphStore((s) => s.toggleLegend);
  const toggleMinimap = useGraphStore((s) => s.toggleMinimap);
  const layoutKind = useGraphStore((s) => s.layoutKind);
  const setLayoutKind = useGraphStore((s) => s.setLayoutKind);
  const resetViewStore = useGraphStore((s) => s.resetView);

  const { fitGraph, centerGraph, resetView } = useGraphCamera();
  const { exportJson, exportPng } = useGraphExport(data);

  return (
    <div className="graph-fullscreen-toolbar glass-panel absolute left-4 right-4 top-4 z-50 flex flex-wrap items-center gap-2 rounded-2xl px-3 py-2 shadow-elevation-4">
      <button type="button" onClick={() => { setFullscreen(false); onBack(); }} className="graph-toolbar-btn flex items-center gap-1.5 px-2">
        <ArrowLeft size={14} />
        <span className="text-xs">Back</span>
      </button>
      <GraphSearch data={data} onSelectNode={(id, k, n) => { onSelectNode(id, k, n); onFocusNode(id); }} />
      <Select
        value={layoutKind}
        onValueChange={(value) => {
          setLayoutKind(value as typeof layoutKind);
        }}
      >
        <SelectTrigger
          size="sm"
          className="w-auto rounded-lg border-overlay-strong bg-overlay-subtle"
        >
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value="swimlane">Swimlanes</SelectItem>
          <SelectItem value="vertical">Vertical</SelectItem>
          <SelectItem value="horizontal">Horizontal</SelectItem>
          <SelectItem value="radial">Radial</SelectItem>
          <SelectItem value="force">Force</SelectItem>
        </SelectContent>
      </Select>
      <GraphDepthControl value={depth} onChange={onDepthChange} />
      <button type="button" title="Legend" onClick={toggleLegend} className="graph-toolbar-btn text-[10px] px-2">Legend</button>
      <button type="button" title="Minimap" onClick={toggleMinimap} className="graph-toolbar-btn text-[10px] px-2">Map</button>
      <button type="button" title="Fit" onClick={() => fitGraph()} className="graph-toolbar-btn"><Maximize2 size={14} /></button>
      <button type="button" title="Center" onClick={() => centerGraph()} className="graph-toolbar-btn"><Focus size={14} /></button>
      <button type="button" title="Layout" onClick={() => setLayoutKind(layoutKind)} className="graph-toolbar-btn"><LayoutGrid size={14} /></button>
      <button type="button" title="Export PNG" onClick={() => void exportPng()} className="graph-toolbar-btn"><Download size={14} /></button>
      <button type="button" title="Export JSON" onClick={() => exportJson()} className="graph-toolbar-btn text-[10px] px-2">JSON</button>
      <button type="button" title="Reset" onClick={() => { resetView(); resetViewStore(); }} className="graph-toolbar-btn"><RotateCcw size={14} /></button>
    </div>
  );
}

export function GraphFullscreen({
  children,
  data,
  depth,
  onDepthChange,
  onBack,
  onSelectNode,
  onFocusNode,
}: GraphFullscreenProps) {
  const fullscreen = useGraphStore((s) => s.fullscreen);

  if (!fullscreen) return null;

  return createPortal(
    <div className="graph-fullscreen fixed inset-0 z-[100] bg-surface-workspace">
      <FullscreenToolbar
        data={data}
        depth={depth}
        onDepthChange={onDepthChange}
        onBack={onBack}
        onSelectNode={onSelectNode}
        onFocusNode={onFocusNode}
      />
      <div className="h-full w-full pt-16">{children}</div>
    </div>,
    document.body,
  );
}

export function GraphFullscreenBackdrop({ active }: { active: boolean }) {
  if (!active) return null;
  return <div className="pointer-events-none fixed inset-0 z-[99] bg-[var(--graph-scrim)]" aria-hidden />;
}
