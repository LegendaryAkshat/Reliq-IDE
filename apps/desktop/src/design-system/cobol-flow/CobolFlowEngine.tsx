import { useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from "react";

import {
  Background,
  Controls,
  MiniMap,
  ReactFlow,
  ReactFlowProvider,
  useReactFlow,
  type Edge,
  type Node,
} from "@xyflow/react";

import "@xyflow/react/dist/style.css";

import type { CobolFlowGraph } from "@/api/client";
import { useDraggableGraphNodes } from "@/design-system/graph/hooks/useDraggableGraphNodes";
import { getGraphDotColor, getGraphExportBackground, getGraphMinimapMask } from "@/lib/graphTheme";
import { cn } from "@/lib/utils";
import { useSettingsStore } from "@/stores/settingsStore";

import { cobolGraphToFlowWithZones } from "./cobolGraphTransform";
import { CobolFlowLegend } from "./CobolFlowLegend";
import { cobolEdgeTypes } from "./edges/CobolFlowEdge";
import { cobolNodeTypes } from "./nodes/CobolFlowNode";
import { cobolZoneNodeTypes } from "./nodes/CobolFlowZoneNode";
import { swimlaneZoneNodeTypes } from "@/design-system/graph/swimlanes";
import type { CobolFlowEdgeData, CobolFlowFilters, CobolFlowNodeData } from "./types";

const cobolFlowNodeTypes = { ...cobolNodeTypes, ...cobolZoneNodeTypes, ...swimlaneZoneNodeTypes };

interface CobolFlowEngineProps {
  graph: CobolFlowGraph;
  filters: CobolFlowFilters;
  onNodeNavigate?: (line: number) => void;
  className?: string;
  showMinimap?: boolean;
  showLegend?: boolean;
  renderToolbar?: (actions: { resetLayout: () => void }) => ReactNode;
  onResetLayoutRef?: (reset: () => void) => void;
}

function buildCopyAdjacency(edges: Edge[]): Map<string, Set<string>> {
  const map = new Map<string, Set<string>>();
  for (const edge of edges) {
    const kind = (edge.data as CobolFlowEdgeData | undefined)?.kind;
    if (kind !== "copy") continue;
    if (!map.has(edge.source)) map.set(edge.source, new Set());
    if (!map.has(edge.target)) map.set(edge.target, new Set());
    map.get(edge.source)!.add(edge.target);
    map.get(edge.target)!.add(edge.source);
  }
  return map;
}

function CobolFlowEngineInner({
  graph,
  filters,
  onNodeNavigate,
  className,
  showMinimap = true,
  showLegend = true,
  renderToolbar,
  onResetLayoutRef,
}: CobolFlowEngineProps) {
  const theme = useSettingsStore((s) => s.theme);
  const { nodes: incomingNodes, edges: incomingEdges } = useMemo(
    () => cobolGraphToFlowWithZones(graph, filters),
    [graph, filters, theme],
  );

  const { nodes, edges, onNodesChange, onEdgesChange, onNodeDragStop, resetPositions } = useDraggableGraphNodes(
    incomingNodes,
    incomingEdges,
  );

  const [focusId, setFocusId] = useState<string | null>(null);
  const copyAdjacency = useMemo(() => buildCopyAdjacency(edges), [edges]);

  const displayNodes = useMemo(() => {
    if (!focusId) return nodes;
    const linked = copyAdjacency.get(focusId);
    if (!linked?.size) return nodes;
    const keep = new Set<string>([focusId, ...linked]);
    return nodes.map((node) => ({
      ...node,
      style: {
        ...node.style,
        opacity: node.type === "cobolZone" ? 0.12 : keep.has(node.id) ? 1 : 0.18,
      },
    }));
  }, [nodes, focusId, copyAdjacency]);

  const displayEdges = useMemo(() => {
    if (!focusId) return edges;
    const linked = copyAdjacency.get(focusId);
    if (!linked?.size) return edges;
    const keep = new Set<string>([focusId, ...linked]);
    return edges.map((edge) => {
      const isCopy = (edge.data as CobolFlowEdgeData | undefined)?.kind === "copy";
      const highlighted = isCopy && keep.has(edge.source) && keep.has(edge.target);
      return {
        ...edge,
        style: {
          ...edge.style,
          opacity: isCopy ? (highlighted ? 1 : 0.1) : 0.2,
        },
      };
    });
  }, [edges, focusId, copyAdjacency]);

  const { fitView } = useReactFlow();
  const hasFitRef = useRef(false);
  const graphIdRef = useRef("");

  const graphId = graph.nodes.map((n) => n.id).join(",");

  useEffect(() => {
    if (graphIdRef.current !== graphId) {
      graphIdRef.current = graphId;
      hasFitRef.current = false;
      setFocusId(null);
    }
  }, [graphId]);

  useEffect(() => {
    if (hasFitRef.current || !nodes.length) return;
    const t = window.setTimeout(() => {
      fitView({ padding: 0.15, duration: 300 });
      hasFitRef.current = true;
    }, 80);
    return () => window.clearTimeout(t);
  }, [fitView, nodes.length, graphId]);

  useEffect(() => {
    onResetLayoutRef?.(resetPositions);
  }, [onResetLayoutRef, resetPositions]);

  const onNodeClick = useCallback(
    (_: React.MouseEvent, node: Node) => {
      if (node.type === "cobolZone") return;
      if (copyAdjacency.has(node.id)) {
        setFocusId((prev) => (prev === node.id ? null : node.id));
      } else {
        setFocusId(null);
      }
      const line = (node.data as unknown as CobolFlowNodeData).line;
      if (line && onNodeNavigate) onNodeNavigate(line);
    },
    [copyAdjacency, onNodeNavigate],
  );

  const onNodeDoubleClick = useCallback(
    (_: React.MouseEvent, node: Node) => {
      const line = (node.data as unknown as CobolFlowNodeData).line;
      if (line && onNodeNavigate) onNodeNavigate(line);
    },
    [onNodeNavigate],
  );

  const onPaneClick = useCallback(() => setFocusId(null), []);

  return (
    <div className={cn("relative flex h-full w-full flex-col", className)}>
      {renderToolbar?.({ resetLayout: resetPositions })}
      <div className="relative min-h-0 flex-1 workspace-bg-graph">
        <ReactFlow
          nodes={displayNodes}
          edges={displayEdges}
          nodeTypes={cobolFlowNodeTypes}
          edgeTypes={cobolEdgeTypes}
          onNodesChange={onNodesChange}
          onEdgesChange={onEdgesChange}
          onNodeDragStop={onNodeDragStop}
          onNodeClick={onNodeClick}
          onNodeDoubleClick={onNodeDoubleClick}
          onPaneClick={onPaneClick}
          minZoom={0.2}
          maxZoom={2.5}
          nodesDraggable
          nodeDragThreshold={2}
          nodesConnectable={false}
          proOptions={{ hideAttribution: true }}
          className="!bg-transparent"
        >
          <Background gap={20} size={1} color={getGraphDotColor()} />
          <Controls className="!border-overlay-strong !bg-surface-card/90 !shadow-elevation-2" showInteractive={false} />
          {showMinimap && (
            <MiniMap
              className="!border-overlay-strong !bg-surface-card/90"
              nodeColor={(n) => {
                if (n.type === "cobolZone") return "var(--overlay-muted)";
                return (n.data as unknown as CobolFlowNodeData).accent ?? "#52525b";
              }}
              maskColor={getGraphMinimapMask()}
            />
          )}
        </ReactFlow>

        {showLegend && <CobolFlowLegend />}
      </div>
    </div>
  );
}

export function CobolFlowEngine(props: CobolFlowEngineProps) {
  return (
    <ReactFlowProvider>
      <CobolFlowEngineInner {...props} />
    </ReactFlowProvider>
  );
}

export function useCobolFlowExport(programName?: string) {
  const exportPng = useCallback(async () => {
    const viewport = document.querySelector(".react-flow__viewport") as HTMLElement | null;
    if (!viewport) return false;
    const { toPng } = await import("html-to-image");
    const dataUrl = await toPng(viewport, {
      backgroundColor: getGraphExportBackground(),
      pixelRatio: 2,
    });
    const a = document.createElement("a");
    a.href = dataUrl;
    a.download = `${programName ?? "cobol-flow"}.png`;
    a.click();
    return true;
  }, [programName]);

  const exportJson = useCallback(
    (graph: CobolFlowGraph) => {
      const blob = new Blob([JSON.stringify(graph, null, 2)], { type: "application/json" });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = `${programName ?? "cobol-flow"}.json`;
      a.click();
      URL.revokeObjectURL(url);
    },
    [programName],
  );

  return { exportPng, exportJson };
}
