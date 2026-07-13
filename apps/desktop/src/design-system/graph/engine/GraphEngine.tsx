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
const EMPTY_EXPANDED_NODE_IDS = new Set<string>();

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
  const d = node.data as {
    kind: string;
    label: string;
    expandable?: boolean;
    child_count?: number;
    hidden_neighbor_count?: number;
  };
  const hiddenCount = d.hidden_neighbor_count ?? d.child_count ?? 0;
  const isExpanded = expandedNodeIds.has(node.id);
  return {
    ...node,
    data: {
      ...node.data,
      is_expanded: isExpanded,
      onExpand:
        d.expandable && hiddenCount > 0 && !isExpanded && onExpandNode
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
    expandedNodeIds = EMPTY_EXPANDED_NODE_IDS,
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
  const lastHighlightSigRef = useRef<string | null>(null);
  const expandNodeRef = useRef(onExpandNode);
  const collapseNodeRef = useRef(onCollapseNode);

  const { fitGraph, focusNode: cameraFocus } = useGraphCamera();
  const { focusNode: pathFocus, clearFocus } = useGraphFocus();
  useGraphKeyboard(!compact);

  const fitGraphRef = useRef(fitGraph);
  expandNodeRef.current = onExpandNode;
  collapseNodeRef.current = onCollapseNode;
  fitGraphRef.current = fitGraph;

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

  const structuralFlowRef = useRef(structuralFlow);
  structuralFlowRef.current = structuralFlow;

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
    const flow = structuralFlowRef.current;
    // #region agent log
    fetch('http://127.0.0.1:7718/ingest/cc43555e-a824-456f-a063-fc02faae2d92',{method:'POST',headers:{'Content-Type':'application/json','X-Debug-Session-Id':'2ded22'},body:JSON.stringify({sessionId:'2ded22',runId:'pre-fix2',hypothesisId:'F',location:'GraphEngine.tsx:layoutEffect',message:'layout effect run',data:{structuralKey,nodeCount:flow.nodes.length,layoutKind,layoutTick,relayoutTick},timestamp:Date.now()})}).catch(()=>{});
    // #endregion

    if (!flow.nodes.length) {
      setNodes([]);
      setEdges([]);
      lastHighlightSigRef.current = null;
      return;
    }

    let cancelled = false;
    setLayoutAnimating(true);

    async function applyLayout() {
      let layouted: Node[];
      let swimlanes: ReturnType<typeof columnStackLayout>["swimlanes"] = [];

      if (layoutKind === "swimlane") {
        const result = columnStackLayout(flow.nodes, flow.edges);
        layouted = result.nodes;
        swimlanes = result.swimlanes;
      } else {
        layouted = await runLayout(flow.nodes, flow.edges, {
          kind: layoutKind,
          centerNodeId: centerIdRef.current,
        });
      }

      if (cancelled) return;

      const pinned = useGraphStore.getState().pinnedNodeIds;
      const merged = mergeLayoutWithPinned(layouted, pinned, prevNodesRef.current).map((n) =>
        enrichNodeData(n, expandedNodeIds, expandNodeRef.current, collapseNodeRef.current),
      );
      prevNodesRef.current = animateNodePositions(prevNodesRef.current, merged);

      const zoneNodes =
        layoutKind === "swimlane" && swimlanes.length
          ? buildSwimlaneZones(swimlanes, computeColumnStackCanvasHeight(merged))
          : [];

      lastHighlightSigRef.current = null;
      setNodes([...zoneNodes, ...merged]);
      setEdges(
        flow.edges.map((e) => ({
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
        requestAnimationFrame(() => fitGraphRef.current(0.2));
        lastFitKeyRef.current = structuralKey;
        lastLayoutTickRef.current = layoutTick;
      }
    }

    void applyLayout();

    return () => {
      cancelled = true;
    };
  }, [structuralKey, layoutTick, relayoutTick, layoutKind, showEdgeLabels, setLayoutAnimating, setNodes, setEdges, expandedNodeIds]);

  useEffect(() => {
    if (!nodes.length) return;

    const highlightSig = [
      focusMode ? "1" : "0",
      flashNodeId ?? "",
      [...highlightedNodeIds].sort().join(","),
      [...highlightedEdgeIds].sort().join(","),
      [...fadedNodeIds].sort().join(","),
      [...expandedNodeIds].sort().join(","),
      String(nodes.length),
    ].join("|");

    // #region agent log
    fetch('http://127.0.0.1:7718/ingest/cc43555e-a824-456f-a063-fc02faae2d92',{method:'POST',headers:{'Content-Type':'application/json','X-Debug-Session-Id':'2ded22'},body:JSON.stringify({sessionId:'2ded22',runId:'post-fix',hypothesisId:'C',location:'GraphEngine.tsx:enrichEffect',message:'enrich/highlight effect',data:{nodesLength:nodes.length,focusMode,flashNodeId,expandedCount:expandedNodeIds.size,highlightSig,skipped:lastHighlightSigRef.current===highlightSig},timestamp:Date.now()})}).catch(()=>{});
    // #endregion

    if (lastHighlightSigRef.current === highlightSig) {
      return;
    }
    lastHighlightSigRef.current = highlightSig;

    setNodes((nds) => {
      let changed = false;
      const next = nds.map((n) => {
        const enriched = enrichNodeData(n, expandedNodeIds, expandNodeRef.current, collapseNodeRef.current);
        const nextData = {
          ...(enriched.data as object),
          faded: focusMode ? fadedNodeIds.has(n.id) : false,
          highlighted: focusMode ? highlightedNodeIds.has(n.id) : false,
          flashing: flashNodeId === n.id,
        };
        const prev = n.data as Record<string, unknown>;
        const nd = nextData as Record<string, unknown>;
        if (
          prev.faded === nd.faded &&
          prev.highlighted === nd.highlighted &&
          prev.flashing === nd.flashing &&
          prev.is_expanded === nd.is_expanded
        ) {
          return n;
        }
        changed = true;
        return { ...enriched, data: nextData };
      });
      return changed ? next : nds;
    });
    setEdges((eds) => {
      let changed = false;
      const next = eds.map((e) => {
        const highlighted = focusMode && highlightedEdgeIds.has(e.id);
        const faded = focusMode && !highlightedEdgeIds.has(e.id);
        const prev = (e.data ?? {}) as { highlighted?: boolean; faded?: boolean };
        if (prev.highlighted === highlighted && prev.faded === faded) {
          return e;
        }
        changed = true;
        return {
          ...e,
          data: {
            ...(e.data as object),
            highlighted,
            faded,
          },
        };
      });
      return changed ? next : eds;
    });
  }, [focusMode, highlightedNodeIds, highlightedEdgeIds, fadedNodeIds, flashNodeId, nodes.length, setNodes, setEdges, expandedNodeIds]);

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
      const ids = sel.map((n) => n.id);
      const prev = useGraphStore.getState().selectedNodeIds;
      const same =
        ids.length === prev.length && ids.every((id, i) => id === prev[i]);
      // #region agent log
      fetch('http://127.0.0.1:7718/ingest/cc43555e-a824-456f-a063-fc02faae2d92',{method:'POST',headers:{'Content-Type':'application/json','X-Debug-Session-Id':'2ded22'},body:JSON.stringify({sessionId:'2ded22',runId:'post-fix',hypothesisId:'D',location:'GraphEngine.tsx:onSelectionChange',message:'selection change',data:{ids,prev,same},timestamp:Date.now()})}).catch(()=>{});
      // #endregion
      if (same) return;
      setSelectedNodeIds(ids);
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
