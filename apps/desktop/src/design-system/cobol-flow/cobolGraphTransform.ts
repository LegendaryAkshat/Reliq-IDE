import type { Edge, Node } from "@xyflow/react";

import type { CobolFlowEdgePayload, CobolFlowGraph, CobolFlowNodePayload } from "@/api/client";
import { buildSwimlaneZones, type SwimlaneSection } from "@/design-system/graph/swimlanes";

import { getCobolEdgeTheme, getCobolFlowPalette, getCobolNodeTheme } from "./cobolFlowTheme";
import type { CobolFlowEdgeData, CobolFlowFilters, CobolFlowNodeData, CobolFlowZoneData, CobolFlowZoneKind } from "./types";
import { DEFAULT_COBOL_FILTERS } from "./types";

const ZONE_BG_BASE = {
  type: "cobolZone" as const,
  draggable: false,
  selectable: false,
  focusable: false,
  connectable: false,
  zIndex: -1,
};

const ZONE_LABEL_BASE = {
  ...ZONE_BG_BASE,
  zIndex: 100,
};

function zoneBaseForKind(kind: CobolFlowZoneKind) {
  if (kind === "sectionBand" || kind === "resourceHeader") return ZONE_LABEL_BASE;
  return ZONE_BG_BASE;
}

function isResourceColVisible(type: string | undefined, filters: CobolFlowFilters): boolean {
  if (!type) return true;
  if (type === "file") return filters.showFile;
  if (type === "db2") return filters.showDb2;
  if (type === "cics") return filters.showCics;
  if (type === "called") return filters.showCalled;
  return true;
}

function computeCanvasHeight(graph: CobolFlowGraph, flowNodes: Node<CobolFlowNodeData>[]): number {
  const baseH = graph.baseH ?? 400;
  let maxBottom = baseH;
  for (const node of flowNodes) {
    if (node.hidden) continue;
    const h = typeof node.style?.height === "number" ? node.style.height : 40;
    maxBottom = Math.max(maxBottom, node.position.y + h);
  }
  return maxBottom + 40;
}

function resColLabel(col: NonNullable<CobolFlowGraph["resCols"]>[number]): string {
  return (col.name ?? col.label ?? "").toUpperCase();
}

function buildVisibleSwimlanes(graph: CobolFlowGraph, filters: CobolFlowFilters): SwimlaneSection[] {
  if (!graph.swimlanes?.length) return [];

  return graph.swimlanes
    .filter((lane) => {
      const laneId = lane.id ?? lane.label.toLowerCase();
      if (laneId === "copy") return filters.showCopy && !!graph.copyPanel;
      if (laneId === "procedure") return true;
      if (laneId.startsWith("res:")) {
        const colType = laneId.slice(4);
        return isResourceColVisible(colType, filters);
      }
      return true;
    })
    .map((lane) => ({
      id: lane.id ?? lane.label.toLowerCase(),
      label: lane.label,
      x: lane.x,
      w: lane.w,
    }));
}

const SECTION_LABEL_WIDTH = 32;
const SECTION_LABEL_MARGIN = 8;
const SECTION_LABEL_PROC_GAP = 16;

function layoutSectionBand(
  paraX: number,
  copyPanel: CobolFlowGraph["copyPanel"],
  s: { y1: number; y2: number },
) {
  const height = Math.max(20, s.y2 - s.y1);

  if (copyPanel) {
    const corridorLeft = copyPanel.x + copyPanel.w;
    const corridorRight = paraX - SECTION_LABEL_PROC_GAP;
    const x = corridorLeft + SECTION_LABEL_MARGIN;
    const width = Math.min(SECTION_LABEL_WIDTH, Math.max(20, corridorRight - x));
    return { x, width, height };
  }

  const x = Math.max(8, paraX - SECTION_LABEL_WIDTH - SECTION_LABEL_PROC_GAP);
  return { x, width: SECTION_LABEL_WIDTH, height };
}

export function buildCobolZoneNodes(
  graph: CobolFlowGraph,
  filters: CobolFlowFilters,
  flowNodes: Node<CobolFlowNodeData>[],
): Node<CobolFlowZoneData>[] {
  const zones: Node<CobolFlowZoneData>[] = [];
  const paraX = graph.paraX ?? 240;
  const paraW = graph.paraW ?? 200;
  const canvasH = computeCanvasHeight(graph, flowNodes);
  const swimlanes = buildVisibleSwimlanes(graph, filters);
  const hasSwimlanes = swimlanes.length > 0;

  if (hasSwimlanes) {
    zones.push(...(buildSwimlaneZones(swimlanes, canvasH) as Node<CobolFlowZoneData>[]));
  }

  if (!hasSwimlanes && filters.showCopy && graph.copyPanel) {
    const cp = graph.copyPanel;
    zones.push({
      ...zoneBaseForKind("copyPanel"),
      id: "zone:copy-panel",
      position: { x: cp.x, y: cp.y },
      style: { width: cp.w, height: Math.max(cp.h, canvasH - cp.y) },
      data: {
        zoneKind: "copyPanel",
        label: (cp.name ?? cp.label ?? "Copy Books").toUpperCase(),
      },
    });
  }

  if (filters.showCopy && graph.copyPanel) {
    const sepX = paraX - 8;
    zones.push({
      ...zoneBaseForKind("columnSeparator"),
      id: "zone:copy-separator",
      position: { x: sepX, y: 22 },
      style: { width: 1, height: Math.max(0, canvasH - 32) },
      data: { zoneKind: "columnSeparator" },
    });
  }

  if (!hasSwimlanes) {
    zones.push({
      ...zoneBaseForKind("procedureColumn"),
      id: "zone:procedure-column",
      position: { x: paraX, y: 0 },
      style: { width: paraW, height: canvasH },
      data: { zoneKind: "procedureColumn", label: "Procedure Division" },
    });
  }

  if (filters.showSectionLabels) {
    for (const s of graph.sections ?? []) {
      const band = layoutSectionBand(paraX, graph.copyPanel, s);
      if (band.height < 4) continue;
      zones.push({
        ...zoneBaseForKind("sectionBand"),
        id: `zone:section:${s.name}`,
        position: { x: band.x, y: s.y1 },
        style: { width: band.width, height: band.height },
        data: { zoneKind: "sectionBand", label: s.name },
      });
    }
  }

  for (const col of graph.resCols ?? []) {
    if (!isResourceColVisible(col.type, filters)) continue;
    const label = resColLabel(col);
    if (!label) continue;

    if (!hasSwimlanes) {
      zones.push({
        ...zoneBaseForKind("resourceHeader"),
        id: `zone:res-header:${col.type ?? label}:${col.x}`,
        position: { x: col.x, y: 0 },
        style: { width: col.w ?? 80, height: 24 },
        data: { zoneKind: "resourceHeader", label },
      });
    }

    zones.push({
      ...zoneBaseForKind("columnSeparator"),
      id: `zone:res-separator:${col.type ?? label}:${col.x}`,
      position: { x: col.x - 8, y: 22 },
      style: { width: 1, height: Math.max(0, canvasH - 32) },
      data: { zoneKind: "columnSeparator" },
    });
  }

  return zones;
}

function isNodeVisible(node: CobolFlowNodePayload, filters: CobolFlowFilters): boolean {
  if (node.cat === "para") return true;
  const t = node.type.toLowerCase();
  if (t === "copy" || node.shape === "copy") return filters.showCopy;
  if (t === "file") return filters.showFile;
  if (t === "db2" || t.includes("table")) return filters.showDb2;
  if (t === "cics") return filters.showCics;
  if (t === "called") return filters.showCalled;
  return true;
}

function isEdgeVisible(edge: CobolFlowEdgePayload, filters: CobolFlowFilters): boolean {
  if (edge.kind === "flow") return filters.showFlow;
  if (edge.kind === "perform") return filters.showPerform;
  if (edge.kind === "goto") return filters.showGoto;
  if (edge.kind === "res") return filters.showResEdges;
  if (edge.kind === "copy") return filters.showCopy && filters.showCopyEdges;
  return true;
}

export function cobolGraphToFlow(
  graph: CobolFlowGraph,
  filters: CobolFlowFilters = DEFAULT_COBOL_FILTERS,
): { nodes: Node<CobolFlowNodeData>[]; edges: Edge<CobolFlowEdgeData>[] } {
  const nodeThemeById = new Map<string, ReturnType<typeof getCobolNodeTheme>>();

  const palette = getCobolFlowPalette();
  const nodes: Node<CobolFlowNodeData>[] = graph.nodes.map((n) => {
    const theme = getCobolNodeTheme(n);
    nodeThemeById.set(n.id, theme);
    const visible = isNodeVisible(n, filters);
    return {
      id: n.id,
      type: "cobolFlow",
      position: { x: n.x, y: n.y },
      style: { width: n.w, height: n.h },
      zIndex: 50,
      draggable: true,
      selectable: true,
      hidden: !visible,
      data: {
        label: n.label,
        detail: n.detail,
        cat: n.cat,
        type: n.type,
        shape: n.shape,
        sub: n.sub ?? theme.label,
        line: n.line,
        accent: theme.accent,
        fill: theme.fill,
        stroke: theme.stroke,
        textColor: palette.nodeText,
        subColor: palette.nodeSubtext,
        hidden: !visible,
      },
    };
  });

  const hiddenNodeIds = new Set(nodes.filter((n) => n.hidden).map((n) => n.id));

  const edges: Edge<CobolFlowEdgeData>[] = graph.edges.map((e, i) => {
    const visible = isEdgeVisible(e, filters) && !hiddenNodeIds.has(e.from) && !hiddenNodeIds.has(e.to);
    const targetTheme = nodeThemeById.get(e.to);
    const { stroke, dashed } = getCobolEdgeTheme(e, targetTheme?.accent);
    const isCopy = e.kind === "copy";
    const isRes = e.kind === "res";
    const edgeType = isCopy ? "cobolCopy" : isRes ? "cobolRes" : "cobolFlow";
    return {
      id: `e-${e.from}-${e.to}-${e.kind}-${i}`,
      source: e.from,
      target: e.to,
      type: edgeType,
      sourceHandle: isCopy ? "copy-out" : undefined,
      targetHandle: isCopy ? "copy-in" : undefined,
      zIndex: 0,
      hidden: !visible,
      animated: e.kind === "perform",
      data: {
        kind: e.kind,
        stroke,
        dashed,
        label: e.label ?? e.condition,
        hidden: !visible,
        corridor: e.corridor,
        routeZone: graph.routeZone,
        corridorGap: graph.corridorGap,
        leftCorridorCols: graph.leftCorridorCols ?? graph.corridorCols,
        rightCorridorCols: graph.rightCorridorCols ?? graph.corridorCols,
      },
    };
  });

  return { nodes, edges };
}

export function cobolGraphToFlowWithZones(
  graph: CobolFlowGraph,
  filters: CobolFlowFilters = DEFAULT_COBOL_FILTERS,
): { nodes: Node[]; edges: Edge<CobolFlowEdgeData>[] } {
  const { nodes: flowNodes, edges } = cobolGraphToFlow(graph, filters);
  const zoneNodes = buildCobolZoneNodes(graph, filters, flowNodes);
  return { nodes: [...zoneNodes, ...flowNodes], edges };
}
