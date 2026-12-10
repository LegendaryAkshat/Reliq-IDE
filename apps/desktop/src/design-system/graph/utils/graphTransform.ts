import { MarkerType, type Edge, type Node } from "@xyflow/react";

import type { SubgraphResponse } from "@/api/client";
import type { GraphEdgeData } from "../edges/DependencyEdge";
import type { GraphNodeData } from "../nodes/DependencyNode";

export interface GraphPayload {
  nodes: {
    id: string;
    kind: string;
    name: string;
    health?: string;
    dependency_count?: number;
    modified?: string | null;
    is_center?: boolean;
    depth_from_center?: number;
    expandable?: boolean;
    child_count?: number;
    hidden_neighbor_count?: number;
  }[];
  edges: { from: string; to: string; rel_type: string; label: string; source_file?: string; line?: number | null }[];
  center?: SubgraphResponse["center"];
}

export function payloadToFlow(
  data: GraphPayload | undefined,
  opts?: {
    collapsedIds?: Set<string>;
    highlightedNodes?: Set<string>;
    highlightedEdges?: Set<string>;
    fadedNodes?: Set<string>;
    showEdgeLabels?: boolean;
  },
): { nodes: Node[]; edges: Edge[]; centerId?: string } {
  if (!data?.nodes.length) return { nodes: [], edges: [] };

  const collapsed = opts?.collapsedIds ?? new Set<string>();
  const hiddenNodes = new Set<string>();

  const childMap = new Map<string, string[]>();
  for (const e of data.edges) {
    if (!childMap.has(e.from)) childMap.set(e.from, []);
    childMap.get(e.from)!.push(e.to);
  }

  function hideDescendants(rootId: string) {
    const queue = [...(childMap.get(rootId) ?? [])];
    while (queue.length) {
      const id = queue.shift()!;
      if (hiddenNodes.has(id)) continue;
      hiddenNodes.add(id);
      queue.push(...(childMap.get(id) ?? []));
    }
  }

  for (const id of collapsed) {
    hideDescendants(id);
  }

  const visibleNodes = data.nodes.filter((n) => !hiddenNodes.has(n.id));
  const visibleIds = new Set(visibleNodes.map((n) => n.id));

  const rawNodes: Node[] = visibleNodes.map((n) => ({
    id: n.id,
    type: "dependency",
    position: { x: 0, y: 0 },
    data: {
      label: n.name,
      kind: n.kind,
      health: n.health,
      modified: n.modified,
      dependency_count: n.dependency_count,
      is_center: n.is_center,
      depth_from_center: n.depth_from_center,
      expandable: n.expandable,
      child_count: n.child_count,
      hidden_neighbor_count: n.hidden_neighbor_count,
      faded: opts?.fadedNodes?.has(n.id) ?? false,
      highlighted: opts?.highlightedNodes?.has(n.id) ?? false,
    } satisfies GraphNodeData,
  }));

  const rawEdges: Edge[] = data.edges
    .filter((e) => visibleIds.has(e.from) && visibleIds.has(e.to))
    .map((e, i) => ({
      id: `e-${e.from}-${e.to}-${i}`,
      source: e.from,
      target: e.to,
      type: "dependency",
      label: e.label,
      data: {
        rel_type: e.rel_type,
        faded: opts?.fadedNodes && !opts.highlightedEdges?.has(`e-${e.from}-${e.to}-${i}`),
        highlighted: opts?.highlightedEdges?.has(`e-${e.from}-${e.to}-${i}`),
        showLabel: opts?.showEdgeLabels ?? false,
      } satisfies GraphEdgeData,
      markerEnd: { type: MarkerType.ArrowClosed, color: undefined },
    }));

  const centerId = data.center?.id ?? data.nodes.find((n) => n.is_center)?.id;
  return { nodes: rawNodes, edges: rawEdges, centerId };
}

export function subgraphToPayload(data: SubgraphResponse): GraphPayload {
  return {
    center: data.center ?? undefined,
    nodes: data.nodes,
    edges: data.edges,
  };
}
