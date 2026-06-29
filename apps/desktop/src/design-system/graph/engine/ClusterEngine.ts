import type { Node, Edge } from "@xyflow/react";

import type { GraphPayload } from "../utils/graphTransform";

const CLUSTER_THRESHOLD = 800;

const KIND_CLUSTER_MAP: Record<string, string> = {
  program: "programs",
  called_program: "programs",
  copybook: "copybooks",
  table: "db2",
  sql_include: "db2",
  variable: "variables",
  jcl_job: "jcl",
  jcl_step: "jcl",
  jcl_proc: "jcl",
  paragraph: "paragraphs",
};

/**
 * Phase 2 — Cluster distant nodes by kind when graph exceeds threshold.
 */
export function clusterGraphPayload(data: GraphPayload, threshold = CLUSTER_THRESHOLD): GraphPayload {
  if (data.nodes.length <= threshold) return data;

  const centerId = data.center?.id ?? data.nodes.find((n) => n.is_center)?.id;
  const nonCenter = data.nodes.filter((n) => n.id !== centerId);
  const centerEdges = data.edges.filter((e) => e.from === centerId || e.to === centerId);
  const centerNeighborIds = new Set<string>();
  for (const e of centerEdges) {
    centerNeighborIds.add(e.from === centerId ? e.to : e.from);
  }

  const toCluster = nonCenter.filter((n) => !centerNeighborIds.has(n.id));
  const keep = data.nodes.filter((n) => n.id === centerId || centerNeighborIds.has(n.id));

  const clusters = new Map<string, typeof toCluster>();
  for (const n of toCluster) {
    const key = KIND_CLUSTER_MAP[n.kind] ?? n.kind;
    if (!clusters.has(key)) clusters.set(key, []);
    clusters.get(key)!.push(n);
  }

  const clusterNodes = [...clusters.entries()].map(([key, items]) => ({
    id: `cluster:${key}`,
    kind: "cluster",
    name: `${key} (${items.length})`,
    health: "healthy",
    dependency_count: items.length,
    is_center: false,
    expandable: true,
    child_count: items.length,
  }));

  const clusterIds = new Set(clusterNodes.map((n) => n.id));
  const keptIds = new Set([...keep.map((n) => n.id), ...clusterIds]);
  const edges = data.edges.filter((e) => keptIds.has(e.from) && keptIds.has(e.to));

  return {
    ...data,
    nodes: [...keep, ...clusterNodes],
    edges,
  };
}

export function shouldCluster(nodeCount: number): boolean {
  return nodeCount > CLUSTER_THRESHOLD;
}

export function filterLazyEdges(edges: Edge[], visibleNodeIds: Set<string>): Edge[] {
  return edges.filter((e) => visibleNodeIds.has(e.source) && visibleNodeIds.has(e.target));
}

export function applyLOD(zoom: number, nodes: Node[]): Node[] {
  if (zoom >= 0.4) return nodes;
  return nodes.map((n) => ({
    ...n,
    data: { ...(n.data as object), lodCompact: true },
  }));
}
