import type { GraphPayload } from "../utils/graphTransform";
import type { GraphViewMode } from "@/stores/graphStore";
import {
  EXPERT_CLUSTER_THRESHOLD,
  GUIDE_CLUSTER_THRESHOLD,
} from "../constants/guideViewKinds";

const PARAGRAPH_ROLLUP_THRESHOLD = 5;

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

function remapEdges(
  edges: GraphPayload["edges"],
  replaceIds: Set<string>,
  clusterId: string,
): GraphPayload["edges"] {
  const seen = new Set<string>();
  const result: GraphPayload["edges"] = [];

  for (const e of edges) {
    const from = replaceIds.has(e.from) ? clusterId : e.from;
    const to = replaceIds.has(e.to) ? clusterId : e.to;
    if (from === to) continue;
    const key = `${from}|${to}|${e.rel_type}`;
    if (seen.has(key)) continue;
    seen.add(key);
    result.push({ ...e, from, to });
  }

  return result;
}

/** Collapse paragraph nodes into a single expandable cluster when count exceeds threshold. */
export function rollupParagraphs(data: GraphPayload): GraphPayload {
  const paragraphs = data.nodes.filter((n) => n.kind === "paragraph");
  if (paragraphs.length <= PARAGRAPH_ROLLUP_THRESHOLD) return data;

  const paragraphIds = new Set(paragraphs.map((p) => p.id));
  const clusterId = "cluster:paragraphs";

  const clusterNode = {
    id: clusterId,
    kind: "cluster",
    name: `${paragraphs.length} paragraphs`,
    health: "healthy",
    dependency_count: paragraphs.length,
    is_center: false,
    expandable: true,
    child_count: paragraphs.length,
  };

  const kept = data.nodes.filter((n) => n.kind !== "paragraph");
  kept.push(clusterNode);

  return {
    ...data,
    nodes: kept,
    edges: remapEdges(data.edges, paragraphIds, clusterId),
  };
}

/**
 * Cluster distant nodes by kind when graph exceeds threshold.
 * In Guide mode uses a lower threshold for readability.
 */
export function clusterGraphPayload(
  data: GraphPayload,
  viewMode: GraphViewMode = "expert",
  threshold?: number,
): GraphPayload {
  const limit = threshold ?? (viewMode === "guide" ? GUIDE_CLUSTER_THRESHOLD : EXPERT_CLUSTER_THRESHOLD);
  if (data.nodes.length <= limit) return data;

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

export function simplifyGraphPayload(data: GraphPayload, viewMode: GraphViewMode): GraphPayload {
  let payload = rollupParagraphs(data);
  payload = clusterGraphPayload(payload, viewMode);
  return payload;
}

export function shouldCluster(nodeCount: number, viewMode: GraphViewMode = "expert"): boolean {
  const limit = viewMode === "guide" ? GUIDE_CLUSTER_THRESHOLD : EXPERT_CLUSTER_THRESHOLD;
  return nodeCount > limit;
}

export function isClusterNodeId(id: string): boolean {
  return id.startsWith("cluster:");
}

export function clusterKindFromId(id: string): string | null {
  if (!isClusterNodeId(id)) return null;
  return id.slice("cluster:".length);
}
