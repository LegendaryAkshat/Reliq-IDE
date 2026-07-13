import { forwardRef, useEffect, useMemo, useState } from "react";

import { ReactFlowProvider } from "@xyflow/react";

import { cn } from "@/lib/utils";
import type { SubgraphResponse } from "@/api/client";
import type { DepthPreset } from "@/stores/graphStore";
import { useGraphStore } from "@/stores/graphStore";

import { GraphFullscreen } from "./components/GraphFullscreen";
import { GraphLegend } from "./components/GraphLegend";
import { GraphMinimap } from "./components/GraphMinimap";
import { GraphToolbar } from "./components/GraphToolbar";
import { NodeInspector } from "./components/NodeInspector";
import { GraphEngine, type GraphCanvasHandle, type GraphPayload } from "./engine/GraphEngine";
import { GraphAIOverlay, type GraphAIMode } from "./overlays/GraphAIOverlay";
import { subgraphToPayload } from "./utils/graphTransform";

export interface GraphCanvasViewProps {
  data: GraphPayload | SubgraphResponse | undefined;
  depth: DepthPreset;
  onDepthChange: (d: DepthPreset) => void;
  onSelect?: (nodeId: string, kind: string, name: string) => void;
  onRecenter?: (nodeId: string, kind: string, name: string) => void;
  onOpenNode?: (nodeId: string, kind: string, name: string) => void;
  onExpandNode?: (nodeId: string, kind: string, name: string) => void;
  onCollapseNode?: (nodeId: string) => void;
  expandedNodeIds?: Set<string>;
  selectedEntity?: { kind: string; name: string; id?: string } | null;
  onCloseInspector?: () => void;
  onOpenSource?: () => void;
  onInspectorRecenter?: (kind: string, name: string, id?: string) => void;
  onClusterExpand?: () => void;
  rankedControls?: boolean;
  onGlobalExpand?: () => void;
  onCollapseToFocus?: () => void;
  emptyMessage?: string;
  compact?: boolean;
  className?: string;
}

function normalizePayload(data: GraphPayload | SubgraphResponse | undefined): GraphPayload | undefined {
  if (!data) return undefined;
  if ("groups" in data) return subgraphToPayload(data);
  return data;
}

const GraphCanvasViewInner = forwardRef<GraphCanvasHandle, GraphCanvasViewProps>(function GraphCanvasViewInner(
  {
    data,
    depth,
    onDepthChange,
    onSelect,
    onRecenter,
    onOpenNode,
    onExpandNode,
    onCollapseNode,
    expandedNodeIds,
    selectedEntity,
    onCloseInspector,
    onOpenSource,
    onInspectorRecenter,
    onClusterExpand,
    rankedControls,
    onGlobalExpand,
    onCollapseToFocus,
    emptyMessage,
    compact = false,
    className,
  },
  ref,
) {
  const payload = useMemo(() => normalizePayload(data), [data]);
  const subgraph = data && "groups" in data ? data : undefined;
  const totalNodeCount = subgraph?.meta?.total_nodes ?? payload?.nodes.length;
  const [aiMode, setAiMode] = useState<GraphAIMode>("none");
  const [inspectorDismissed, setInspectorDismissed] = useState(false);

  useEffect(() => {
    setInspectorDismissed(false);
  }, [selectedEntity?.id]);

  const handleSelect = (nodeId: string, kind: string, name: string) => {
    setInspectorDismissed(false);
    onSelect?.(nodeId, kind, name);
  };

  const handleCloseInspector = () => {
    setInspectorDismissed(true);
    onCloseInspector?.();
  };

  const handleFocusNode = (id: string) => {
    if (ref && typeof ref !== "function" && ref.current) {
      ref.current.focusNode(id);
    }
  };

  const handleClusterExpand = () => {
    onClusterExpand?.();
  };

  const graphContent = (
    <div className={cn("relative h-full w-full", className)}>
      {!compact && (
        <GraphToolbar
          data={payload}
          depth={depth}
          onDepthChange={onDepthChange}
          onSelectNode={(id, k, n) => handleSelect(id, k, n)}
          onFocusNode={handleFocusNode}
          totalNodeCount={totalNodeCount}
          compact={compact}
          rankedControls={rankedControls}
          onGlobalExpand={onGlobalExpand}
          onCollapseToFocus={onCollapseToFocus}
        />
      )}
      <GraphEngine
        ref={ref}
        data={payload}
        onSelect={handleSelect}
        onRecenter={onRecenter}
        onOpenNode={onOpenNode}
        onExpandNode={onExpandNode}
        onCollapseNode={onCollapseNode}
        expandedNodeIds={expandedNodeIds}
        onClusterExpand={handleClusterExpand}
        emptyMessage={emptyMessage}
        compact={compact}
      />
      {!compact && <GraphMinimap />}
      {!compact && <GraphLegend />}
      {!compact && (
        <NodeInspector
          entity={inspectorDismissed ? null : selectedEntity ?? null}
          data={subgraph}
          onClose={handleCloseInspector}
          onOpenSource={onOpenSource}
          onRecenter={onInspectorRecenter}
        />
      )}
      {!compact && <GraphAIOverlay mode={aiMode} onModeChange={setAiMode} />}
    </div>
  );

  return (
    <>
      {graphContent}
      <GraphFullscreen
        data={payload}
        depth={depth}
        onDepthChange={onDepthChange}
        onBack={() => {}}
        onSelectNode={(id, k, n) => handleSelect(id, k, n)}
        onFocusNode={handleFocusNode}
      >
        {graphContent}
      </GraphFullscreen>
    </>
  );
});

export const GraphCanvasView = forwardRef<GraphCanvasHandle, GraphCanvasViewProps>(function GraphCanvasView(props, ref) {
  return (
    <ReactFlowProvider>
      <GraphCanvasViewInner {...props} ref={ref} />
    </ReactFlowProvider>
  );
});

export const DependencyGraphCanvas = GraphCanvasView;

export type { GraphCanvasHandle, GraphPayload };
