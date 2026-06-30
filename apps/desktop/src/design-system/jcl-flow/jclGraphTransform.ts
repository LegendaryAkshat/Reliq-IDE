import type { Edge, Node } from "@xyflow/react";

import type { JclFlowGraph, JclFlowNodePayload } from "@/api/client";
import { buildSwimlaneZones } from "@/design-system/graph/swimlanes";
import { resolveJclAccent } from "@/design-system/graph/theme/nodeAccentTheme";

import { getJclEdgeTheme } from "./jclFlowTheme";
import { isEdgeVisible, isNodeVisible, nodeHasChildren, procGroupDrawY } from "./jclCollapse";
import type { JclFlowEdgeData, JclFlowFilters, JclFlowNodeData, JclFlowZoneData } from "./types";

const ZONE_BASE = {
  type: "jclZone" as const,
  draggable: false,
  selectable: false,
  focusable: false,
  connectable: false,
  zIndex: -1,
};

function computeCanvasHeight(graph: JclFlowGraph, flowNodes: Node<JclFlowNodeData>[]): number {
  const baseH = graph.baseH ?? 400;
  let maxBottom = baseH;
  for (const node of flowNodes) {
    if (node.hidden) continue;
    const h = typeof node.style?.height === "number" ? node.style.height : 44;
    maxBottom = Math.max(maxBottom, node.position.y + h);
  }
  return maxBottom + 40;
}

function buildStepBandZones(graph: JclFlowGraph, canvasH: number): Node<JclFlowZoneData>[] {
  const zones: Node<JclFlowZoneData>[] = [];
  const seen = new Set<number>();

  for (const node of graph.nodes) {
    if (node.bandTop == null || node.bandH == null) continue;
    if (seen.has(node.bandTop)) continue;
    seen.add(node.bandTop);
    zones.push({
      ...ZONE_BASE,
      id: `zone:band:${node.bandTop}`,
      position: { x: 0, y: node.bandTop },
      style: { width: graph.baseW ?? 1200, height: node.bandH },
      data: { zoneKind: "stepBand" },
    });
  }

  if (!zones.length && canvasH > 0) return zones;
  return zones;
}

function buildProcGroupZones(
  graph: JclFlowGraph,
  collapsedIds: Set<string>,
): Node<JclFlowZoneData>[] {
  const zones: Node<JclFlowZoneData>[] = [];

  for (const node of graph.nodes) {
    if (node.type !== "PROC_GROUP" || collapsedIds.has(node.id)) continue;
    if (node.boxX == null || node.boxY == null || node.boxW == null || node.boxH == null) continue;
    zones.push({
      ...ZONE_BASE,
      id: `zone:proc:${node.id}`,
      position: { x: node.boxX, y: node.boxY },
      style: { width: node.boxW, height: node.boxH },
      data: { zoneKind: "procGroupBox", label: node.label },
      zIndex: 0,
    });
  }

  return zones;
}

function edgeVisibleByFilter(
  kind: string,
  filters: JclFlowFilters,
): boolean {
  if (kind === "input") return filters.showInputEdges;
  if (kind === "output") return filters.showOutputEdges;
  return filters.showExecEdges;
}

export function jclGraphToFlow(
  graph: JclFlowGraph,
  filters: JclFlowFilters,
  collapsedIds: Set<string>,
): { nodes: Node<JclFlowNodeData>[]; edges: Edge<JclFlowEdgeData>[] } {
  const payloadNodes = graph.nodes;

  const flowNodes: Node<JclFlowNodeData>[] = payloadNodes
    .filter((n) => isNodeVisible(n, payloadNodes, graph.edges, collapsedIds))
    .map((n) => {
      const style = resolveJclAccent(n.type);
      const drawY = procGroupDrawY(n, collapsedIds);
      return {
        id: n.id,
        type: "jclFlow",
        position: { x: n.x, y: drawY },
        style: { width: n.w, height: n.h },
        zIndex: n.type === "PROC_GROUP" ? 20 : 10,
        data: {
          label: n.label,
          nodeType: n.type,
          subtitle: n.subtitle,
          tooltip: n.tooltip,
          line: n.line,
          file: n.file,
          externalKey: n.externalKey,
          fill: style.fill,
          stroke: style.accent,
          textColor: style.text,
          subColor: style.subtext,
          borderColor: style.border,
          hasChildren: nodeHasChildren(n),
          procGroupId: n.procGroupId,
          collapsedY: n.collapsedY,
          boxX: n.boxX,
          boxY: n.boxY,
          boxW: n.boxW,
          boxH: n.boxH,
        },
      };
    });

  const flowEdges: Edge<JclFlowEdgeData>[] = graph.edges
    .filter((e) => isEdgeVisible(e, payloadNodes, graph.edges, collapsedIds))
    .filter((e) => edgeVisibleByFilter(e.kind, filters))
    .map((e) => {
      const theme = getJclEdgeTheme(e);
      return {
        id: `${e.from}->${e.to}:${e.label}`,
        source: e.from,
        target: e.to,
        type: "jclFlow",
        zIndex: 0,
        data: {
          kind: e.kind,
          role: e.role,
          stroke: theme.stroke,
          labelColor: theme.labelColor,
          dashed: theme.dashed,
          label: e.label,
        },
      };
    });

  return { nodes: flowNodes, edges: flowEdges };
}

export function jclGraphToFlowWithZones(
  graph: JclFlowGraph,
  filters: JclFlowFilters,
  collapsedIds: Set<string>,
): { nodes: Node[]; edges: Edge[] } {
  const { nodes: flowNodes, edges } = jclGraphToFlow(graph, filters, collapsedIds);
  const canvasH = computeCanvasHeight(graph, flowNodes);
  const zones: Node[] = [];

  if (filters.showSections && graph.swimlanes?.length) {
    const lanes = graph.swimlanes.map((lane) => ({
      id: lane.id ?? lane.label.toLowerCase().replace(/\s+/g, "_"),
      label: lane.label,
      x: lane.x,
      w: lane.w,
    }));
    zones.push(...buildSwimlaneZones(lanes, canvasH));
  }

  zones.push(...buildStepBandZones(graph, canvasH));
  zones.push(...buildProcGroupZones(graph, collapsedIds));

  return { nodes: [...zones, ...flowNodes], edges };
}

export type { JclFlowNodePayload };
