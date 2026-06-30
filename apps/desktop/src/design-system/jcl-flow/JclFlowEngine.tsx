import { useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from "react";

import {
  Background,
  Controls,
  MiniMap,
  ReactFlow,
  ReactFlowProvider,
  useReactFlow,
  type Node,
} from "@xyflow/react";

import "@xyflow/react/dist/style.css";

import type { JclFlowGraph } from "@/api/client";
import { useDraggableGraphNodes } from "@/design-system/graph/hooks/useDraggableGraphNodes";
import { swimlaneZoneNodeTypes } from "@/design-system/graph/swimlanes";
import { getGraphDotColor, getGraphExportBackground, getGraphMinimapMask } from "@/lib/graphTheme";
import { cn } from "@/lib/utils";
import { useSettingsStore } from "@/stores/settingsStore";

import { jclEdgeTypes } from "./edges/JclFlowEdge";
import { jclGraphToFlowWithZones } from "./jclGraphTransform";
import { JclFlowLegend } from "./JclFlowLegend";
import { jclNodeTypes } from "./nodes/JclFlowNode";
import { jclZoneNodeTypes } from "./nodes/JclFlowZoneNode";
import type { JclFlowFilters, JclFlowNodeData } from "./types";

const jclFlowNodeTypes = { ...jclNodeTypes, ...jclZoneNodeTypes, ...swimlaneZoneNodeTypes };

interface JclFlowEngineProps {
  graph: JclFlowGraph;
  filters: JclFlowFilters;
  onNodeNavigate?: (line: number) => void;
  onOpenRelated?: (externalKey: string, label?: string) => void;
  className?: string;
  showMinimap?: boolean;
  showLegend?: boolean;
  renderToolbar?: (actions: { resetLayout: () => void; toggleSections: () => void; showSections: boolean }) => ReactNode;
  onResetLayoutRef?: (reset: () => void) => void;
}

function JclFlowEngineInner({
  graph,
  filters,
  onNodeNavigate,
  onOpenRelated,
  className,
  showMinimap = true,
  showLegend = true,
  renderToolbar,
  onResetLayoutRef,
}: JclFlowEngineProps) {
  const theme = useSettingsStore((s) => s.theme);
  const [collapsedIds, setCollapsedIds] = useState<Set<string>>(new Set());
  const [showSections, setShowSections] = useState(filters.showSections);

  const effectiveFilters = useMemo(
    () => ({ ...filters, showSections }),
    [filters, showSections],
  );

  const { nodes: incomingNodes, edges: incomingEdges } = useMemo(
    () => jclGraphToFlowWithZones(graph, effectiveFilters, collapsedIds),
    [graph, effectiveFilters, collapsedIds, theme],
  );

  const { nodes, edges, onNodesChange, onEdgesChange, onNodeDragStop, resetPositions } = useDraggableGraphNodes(
    incomingNodes,
    incomingEdges,
  );

  const { fitView } = useReactFlow();
  const hasFitRef = useRef(false);
  const graphIdRef = useRef("");

  const graphId = graph.nodes.map((n) => n.id).join(",");

  useEffect(() => {
    if (graphIdRef.current !== graphId) {
      graphIdRef.current = graphId;
      hasFitRef.current = false;
      setCollapsedIds(new Set());
    }
  }, [graphId]);

  useEffect(() => {
    if (hasFitRef.current || !nodes.length) return;
    const t = window.setTimeout(() => {
      fitView({ padding: 0.12, duration: 300 });
      hasFitRef.current = true;
    }, 80);
    return () => window.clearTimeout(t);
  }, [fitView, nodes.length, graphId]);

  useEffect(() => {
    onResetLayoutRef?.(resetPositions);
  }, [onResetLayoutRef, resetPositions]);

  const toggleCollapse = useCallback(
    (nodeId: string) => {
      setCollapsedIds((prev) => {
        const next = new Set(prev);
        if (next.has(nodeId)) next.delete(nodeId);
        else next.add(nodeId);
        return next;
      });
      window.setTimeout(() => fitView({ padding: 0.12, duration: 250 }), 50);
    },
    [fitView],
  );

  const onNodeClick = useCallback(
    (event: React.MouseEvent, node: Node) => {
      if (node.type === "swimlaneZone" || node.type === "jclZone") return;

      const target = event.target as HTMLElement;
      if (target.closest("[data-collapse-toggle]")) {
        toggleCollapse(node.id);
        return;
      }

      const d = node.data as JclFlowNodeData;
      if (d.line && onNodeNavigate) onNodeNavigate(d.line);
    },
    [onNodeNavigate, toggleCollapse],
  );

  const onNodeDoubleClick = useCallback(
    (_: React.MouseEvent, node: Node) => {
      if (node.type !== "jclFlow") return;
      const d = node.data as JclFlowNodeData;
      if (d.externalKey && onOpenRelated) {
        onOpenRelated(d.externalKey, d.label);
        return;
      }
      if (d.line && onNodeNavigate) onNodeNavigate(d.line);
    },
    [onNodeNavigate, onOpenRelated],
  );

  const toggleSections = useCallback(() => setShowSections((v) => !v), []);

  return (
    <div className={cn("relative flex h-full w-full flex-col", className)}>
      {renderToolbar?.({ resetLayout: resetPositions, toggleSections, showSections })}
      <div className="relative min-h-0 flex-1 workspace-bg-graph">
        <ReactFlow
          nodes={nodes}
          edges={edges}
          nodeTypes={jclFlowNodeTypes}
          edgeTypes={jclEdgeTypes}
          onNodesChange={onNodesChange}
          onEdgesChange={onEdgesChange}
          onNodeDragStop={onNodeDragStop}
          onNodeClick={onNodeClick}
          onNodeDoubleClick={onNodeDoubleClick}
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
                if (n.type === "swimlaneZone" || n.type === "jclZone") return "var(--overlay-muted)";
                return (n.data as JclFlowNodeData).stroke ?? "#52525b";
              }}
              maskColor={getGraphMinimapMask()}
            />
          )}
        </ReactFlow>
        {showLegend && <JclFlowLegend />}
      </div>
    </div>
  );
}

export function JclFlowEngine(props: JclFlowEngineProps) {
  return (
    <ReactFlowProvider>
      <JclFlowEngineInner {...props} />
    </ReactFlowProvider>
  );
}

export function useJclFlowExport(jobName?: string) {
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
    a.download = `${jobName ?? "jcl-flow"}.png`;
    a.click();
    return true;
  }, [jobName]);

  const exportJson = useCallback(
    (graph: JclFlowGraph) => {
      const blob = new Blob([JSON.stringify(graph, null, 2)], { type: "application/json" });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = `${jobName ?? "jcl-flow"}.json`;
      a.click();
      URL.revokeObjectURL(url);
    },
    [jobName],
  );

  return { exportPng, exportJson };
}
