import {
  forwardRef,
  useCallback,
  useEffect,
  useImperativeHandle,
  useMemo,
  useRef,
  useState,
} from "react";

import {
  ReactFlow,
  SelectionMode,
  useEdgesState,
  useNodesState,
  useOnViewportChange,
  type Edge,
  type Node,
  type OnNodeDrag,
  type OnSelectionChangeParams,
} from "@xyflow/react";

import "@xyflow/react/dist/style.css";

import { cn } from "@/lib/utils";
import { useGraphStore } from "@/stores/graphStore";

import { edgeTypes } from "../edges/DependencyEdge";
import { useGraphFocus } from "../hooks/useGraphFocus";
import { useGraphKeyboard } from "../hooks/useGraphKeyboard";
import { runLayout } from "../layouts/layoutPipeline";
import { columnStackLayout, computeColumnStackCanvasHeight } from "../layouts/columnStackLayout";
import { nodeTypes } from "../nodes/DependencyNode";
import { buildSwimlaneZones, swimlaneZoneNodeTypes } from "../swimlanes";
import { payloadToFlow, type GraphPayload } from "../utils/graphTransform";
import {
  clusterKindFromId,
  isClusterNodeId,
  shouldCluster,
  simplifyGraphPayload,
} from "./ClusterEngine";

import { mergeLayoutWithPinned } from "../hooks/useDraggableGraphNodes";
import { GraphBackground } from "./GraphBackground";
import { useGraphCamera } from "./GraphCamera";
import { showToast } from "@/lib/toast";

const SWIMLANE_NODE_LIMIT = 40;

const graphNodeTypes = { ...nodeTypes, ...swimlaneZoneNodeTypes };

export interface GraphCanvasHandle {
  fitView: () => void;
  relayout: () => void;
  focusNode: (id: string) => void;
}

interface GraphEngineProps {
  data: GraphPayload | undefined;
  onSelect?: (nodeId: string, kind: string, name: string) => void;
  onRecenter?: (nodeId: string, kind: string, name: string) => void;
  onOpenNode?: (nodeId: string, kind: string, name: string) => void;
  onExpandNode?: (nodeId: string, kind: string, name: string) => void;
  onCollapseNode?: (nodeId: string) => void;
  expandedNodeIds?: Set<string>;
  onClusterExpand?: () => void;
  emptyMessage?: string;
  compact?: boolean;
  showEdgeLabels?: boolean;
  className?: string;
}

function animateNodePositions(from: Node[], to: Node[]): Node[] {
  return to.map((target) => {
    const prev = from.find((n) => n.id === target.id);
    if (!prev) return target;
    return { ...target, position: target.position };
  });
}

function enrichNodeData(
  node: Node,
  expandedNodeIds: Set<string>,
  onExpandNode?: (nodeId: string, kind: string, name: string) => void,
  onCollapseNode?: (nodeId: string) => void,
): Node {
  const d = node.data as { kind: string; label: string; expandable?: boolean; child_count?: number };
  const isExpanded = expandedNodeIds.has(node.id);
  return {
    ...node,
    data: {
      ...node.data,
      is_expanded: isExpanded,
      onExpand:
        d.expandable && (d.child_count ?? 0) > 0 && !isExpanded && onExpandNode
          ? () => onExpandNode(node.id, d.kind, d.label)
          : undefined,
      onCollapse: isExpanded && onCollapseNode ? () => onCollapseNode(node.id) : undefined,
    },
  };
}

function GraphEngineInner(
  {
    data,
    onSelect,
    onOpenNode,
    onExpandNode,
    onCollapseNode,
    expandedNodeIds = new Set<string>(),
    onClusterExpand,
    emptyMessage = "No dependencies within the selected depth.",
    compact = false,
    showEdgeLabels = false,
    className,
  }: GraphEngineProps,
  ref: React.Ref<GraphCanvasHandle>,
) {
  const layoutKind = useGraphStore((s) => s.layoutKind);
  const viewMode = useGraphStore((s) => s.viewMode);
  const setLayoutKind = useGraphStore((s) => s.setLayoutKind);
  const swimlaneUserOverride = useGraphStore((s) => s.swimlaneUserOverride);
  const collapsedNodeIds = useGraphStore((s) => s.collapsedNodeIds);
  const highlightedNodeIds = useGraphStore((s) => s.highlightedNodeIds);
  const highlightedEdgeIds = useGraphStore((s) => s.highlightedEdgeIds);
  const fadedNodeIds = useGraphStore((s) => s.fadedNodeIds);
  const focusMode = useGraphStore((s) => s.focusMode);
  const flashNodeId = useGraphStore((s) => s.flashNodeId);
  const setViewport = useGraphStore((s) => s.setViewport);
  const setSelectedNodeIds = useGraphStore((s) => s.setSelectedNodeIds);
  const setFlashNodeId = useGraphStore((s) => s.setFlashNodeId);
  const layoutAnimating = useGraphStore((s) => s.layoutAnimating);
  const setLayoutAnimating = useGraphStore((s) => s.setLayoutAnimating);
  const pinNode = useGraphStore((s) => s.pinNode);
  const relayoutTick = useGraphStore((s) => s.relayoutTick);

  const [nodes, setNodes, onNodesChange] = useNodesState<Node>([]);
  const [edges, setEdges, onEdgesChange] = useEdgesState<Edge>([]);
  const [layoutTick, setLayoutTick] = useState(0);
  const prevNodesRef = useRef<Node[]>([]);
  const centerIdRef = useRef<string | undefined>(undefined);
  const lastFitKeyRef = useRef<string | null>(null);
  const lastLayoutTickRef = useRef(0);

  const { fitGraph, focusNode: cameraFocus } = useGraphCamera();
  const { focusNode: pathFocus, clearFocus } = useGraphFocus();
  useGraphKeyboard(!compact);

  useImperativeHandle(ref, () => ({
    fitView: () => fitGraph(),
    relayout: () => setLayoutTick((t) => t + 1),
    focusNode: (id: string) => cameraFocus(id),
  }));

  const structuralFlow = useMemo(() => {
    let payload = data;
    if (payload) {
      const needsSimplify =
        viewMode === "guide" ||
        shouldCluster(payload.nodes.length, viewMode) ||
        payload.nodes.some((n) => n.kind === "paragraph");
      if (needsSimplify) {
        payload = simplifyGraphPayload(payload, viewMode);
      }
    }
    const flow = payloadToFlow(payload, {
      collapsedIds: collapsedNodeIds,
      showEdgeLabels,
    });
    centerIdRef.current = flow.centerId;
    return flow;
  }, [data, collapsedNodeIds, showEdgeLabels, viewMode]);

  useEffect(() => {
    if (
      structuralFlow.nodes.length > SWIMLANE_NODE_LIMIT &&
      layoutKind === "swimlane" &&
      !swimlaneUserOverride
    ) {
      setLayoutKind("radial");
      showToast("Swimlanes work best under 40 nodes — switched to Radial layout", "info");
    }
  }, [structuralFlow.nodes.length, layoutKind, swimlaneUserOverride, setLayoutKind]);

  const structuralKey = useMemo(() => {
    const nodeIds = structuralFlow.nodes.map((n) => n.id).sort().join(",");
    const edgeSig = structuralFlow.edges.map((e) => `${e.source}->${e.target}`).sort().join(",");
    const collapsed = [...collapsedNodeIds].sort().join(",");
    return `${layoutKind}|${centerIdRef.current ?? ""}|${nodeIds}|${edgeSig}|${collapsed}`;
  }, [structuralFlow, layoutKind, collapsedNodeIds]);

  useEffect(() => {
    if (!structuralFlow.nodes.length) {
      setNodes([]);
      setEdges([]);
      return;
    }

    let cancelled = false;
    setLayoutAnimating(true);

    async function applyLayout() {
      let layouted: Node[];
      let swimlanes: ReturnType<typeof columnStackLayout>["swimlanes"] = [];

      if (layoutKind === "swimlane") {
        const result = columnStackLayout(structuralFlow.nodes, structuralFlow.edges);
        layouted = result.nodes;
        swimlanes = result.swimlanes;
      } else {
        layouted = await runLayout(structuralFlow.nodes, structuralFlow.edges, {
          kind: layoutKind,
          centerNodeId: centerIdRef.current,
        });
      }

      if (cancelled) return;

      const pinned = useGraphStore.getState().pinnedNodeIds;
      const merged = mergeLayoutWithPinned(layouted, pinned, prevNodesRef.current).map((n) =>
        enrichNodeData(n, expandedNodeIds, onExpandNode, onCollapseNode),
      );
      prevNodesRef.current = animateNodePositions(prevNodesRef.current, merged);

      const zoneNodes =
        layoutKind === "swimlane" && swimlanes.length
          ? buildSwimlaneZones(swimlanes, computeColumnStackCanvasHeight(merged))
          : [];

      setNodes([...zoneNodes, ...merged]);
      setEdges(
        structuralFlow.edges.map((e) => ({
          ...e,
          data: {
            ...(e.data as object),
            showLabel: showEdgeLabels,
          },
        })),
      );
      setLayoutAnimating(false);
      const structuralChanged = lastFitKeyRef.current !== structuralKey;
      const relayoutRequested = lastLayoutTickRef.current !== layoutTick;
      if (structuralChanged || relayoutRequested) {
        requestAnimationFrame(() => fitGraph(0.2));
        lastFitKeyRef.current = structuralKey;
        lastLayoutTickRef.current = layoutTick;
      }
    }

    void applyLayout();

    return () => {
      cancelled = true;
    };
  }, [structuralKey, layoutTick, relayoutTick, layoutKind, showEdgeLabels, structuralFlow.nodes, structuralFlow.edges, fitGraph, setLayoutAnimating, setNodes, setEdges, expandedNodeIds, onExpandNode, onCollapseNode]);

  useEffect(() => {
    if (!nodes.length) return;

    setNodes((nds) =>
      nds.map((n) => {
        const enriched = enrichNodeData(n, expandedNodeIds, onExpandNode, onCollapseNode);
        return {
          ...enriched,
          data: {
            ...(enriched.data as object),
            faded: focusMode ? fadedNodeIds.has(n.id) : false,
            highlighted: focusMode ? highlightedNodeIds.has(n.id) : false,
            flashing: flashNodeId === n.id,
          },
        };
      }),
    );
    setEdges((eds) =>
      eds.map((e) => ({
        ...e,
        data: {
          ...(e.data as object),
          highlighted: focusMode && highlightedEdgeIds.has(e.id),
          faded: focusMode && !highlightedEdgeIds.has(e.id),
        },
      })),
    );
  }, [focusMode, highlightedNodeIds, highlightedEdgeIds, fadedNodeIds, flashNodeId, nodes.length, setNodes, setEdges, expandedNodeIds, onExpandNode, onCollapseNode]);

  useOnViewportChange({
    onEnd: (vp) => setViewport(vp),
  });

  const onNodeClick = useCallback(
    (event: React.MouseEvent, node: Node) => {
      if (node.type === "swimlaneZone") return;
      const d = node.data as { kind: string; label: string };
      if (event.shiftKey) {
        setSelectedNodeIds([...useGraphStore.getState().selectedNodeIds, node.id]);
      } else {
        setSelectedNodeIds([node.id]);
        if (viewMode === "guide") {
          pathFocus(node.id, structuralFlow.nodes.map((n) => n.id), structuralFlow.edges);
        }
      }
      onSelect?.(node.id, d.kind, d.label);
    },
    [onSelect, pathFocus, structuralFlow.nodes, structuralFlow.edges, setSelectedNodeIds, viewMode],
  );

  const onNodeDoubleClick = useCallback(
    (_: React.MouseEvent, node: Node) => {
      if (node.type === "swimlaneZone") return;
      const d = node.data as { kind: string; label: string };
      if (isClusterNodeId(node.id)) {
        const kind = clusterKindFromId(node.id);
        showToast("Expanding grouped nodes…", "info");
        onClusterExpand?.();
        return;
      }
      onOpenNode?.(node.id, d.kind, d.label);
    },
    [onOpenNode, onClusterExpand],
  );

  const onNodeDragStop: OnNodeDrag<Node> = useCallback(
    (_, node) => {
      if (node.type === "swimlaneZone") return;
      pinNode(node.id);
    },
    [pinNode],
  );

  const onPaneClick = useCallback(() => {
    clearFocus();
    setSelectedNodeIds([]);
  }, [clearFocus, setSelectedNodeIds]);

  const onSelectionChange = useCallback(
    ({ nodes: sel }: OnSelectionChangeParams) => {
      setSelectedNodeIds(sel.map((n) => n.id));
    },
    [setSelectedNodeIds],
  );

  useEffect(() => {
    if (!flashNodeId) return;
    const t = window.setTimeout(() => setFlashNodeId(null), 1500);
    return () => window.clearTimeout(t);
  }, [flashNodeId, setFlashNodeId]);

  return (
    <div className={cn("graph-engine relative h-full w-full", className)}>
      <GraphBackground />
      {nodes.length === 0 && !layoutAnimating && (
        <div className="absolute inset-0 z-10 flex items-center justify-center pointer-events-none">
          <p className="rounded-xl border border-overlay bg-surface-card/95 px-5 py-3 text-sm text-cx-muted shadow-elevation-2 backdrop-blur-sm">
            {emptyMessage}
          </p>
        </div>
      )}
      <ReactFlow
        nodes={nodes}
        edges={edges}
        onNodesChange={onNodesChange}
        onEdgesChange={onEdgesChange}
        onNodeDragStop={onNodeDragStop}
        nodeTypes={graphNodeTypes}
        edgeTypes={edgeTypes}
        onNodeClick={onNodeClick}
        onNodeDoubleClick={onNodeDoubleClick}
        onPaneClick={onPaneClick}
        onSelectionChange={onSelectionChange}
        selectionMode={SelectionMode.Partial}
        selectionOnDrag
        selectionKeyCode="Shift"
        panOnDrag
        panActivationKeyCode="Space"
        panOnScroll={false}
        zoomOnScroll
        zoomOnPinch
        zoomOnDoubleClick={false}
        minZoom={0.05}
        maxZoom={2}
        onlyRenderVisibleElements
        elevateNodesOnSelect
        nodesDraggable
        nodeDragThreshold={2}
        nodesConnectable={false}
        elementsSelectable
        proOptions={{ hideAttribution: true }}
      />
      {layoutAnimating && (
        <div className="pointer-events-none absolute inset-0 z-20 flex items-center justify-center bg-overlay-muted backdrop-blur-[1px]">
          <div className="rounded-lg border border-overlay-strong bg-surface-card/90 px-4 py-2 text-xs text-cx-muted">Computing layout…</div>
        </div>
      )}
    </div>
  );
}

export const GraphEngine = forwardRef<GraphCanvasHandle, GraphEngineProps>(GraphEngineInner);

export type { GraphPayload };
