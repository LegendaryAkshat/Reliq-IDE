import type { JclFlowNodePayload } from "@/api/client";

export function nodeHasChildren(n: JclFlowNodePayload): boolean {
  return !!(n.hasChildren || (n.childIds && n.childIds.length) || n.type === "PROC_GROUP");
}

export function procGroupDrawY(n: JclFlowNodePayload, collapsedIds: Set<string>): number {
  if (n.type === "PROC_GROUP" && collapsedIds.has(n.id) && n.collapsedY != null) {
    return n.collapsedY;
  }
  return n.y;
}

export function isHiddenByCollapse(
  nodeId: string,
  nodes: JclFlowNodePayload[],
  edges: { from: string; to: string; role?: string }[],
  collapsedIds: Set<string>,
  visiting = new Set<string>(),
): boolean {
  if (visiting.has(nodeId)) return false;
  visiting.add(nodeId);

  const self = nodes.find((n) => n.id === nodeId);
  if (self?.procGroupId && collapsedIds.has(self.procGroupId)) return true;

  for (const e of edges) {
    if (e.to !== nodeId) continue;
    if (e.role === "spine" || e.role === "group") continue;
    const parent = nodes.find((n) => n.id === e.from);
    if (!parent) continue;
    if (parent.type === "PROC_GROUP") continue;
    if (parent.procGroupId && collapsedIds.has(parent.procGroupId)) continue;
    if (collapsedIds.has(e.from)) return true;
    if (isHiddenByCollapse(e.from, nodes, edges, collapsedIds, visiting)) return true;
  }
  return false;
}

export function isNodeVisible(
  n: JclFlowNodePayload,
  nodes: JclFlowNodePayload[],
  edges: { from: string; to: string; role?: string }[],
  collapsedIds: Set<string>,
): boolean {
  return !isHiddenByCollapse(n.id, nodes, edges, collapsedIds);
}

export function isEdgeVisible(
  e: { from: string; to: string; role?: string },
  nodes: JclFlowNodePayload[],
  edges: { from: string; to: string; role?: string }[],
  collapsedIds: Set<string>,
): boolean {
  if (e.role === "group") return false;
  const a = nodes.find((n) => n.id === e.from);
  const b = nodes.find((n) => n.id === e.to);
  if (!a || !b) return false;
  return isNodeVisible(a, nodes, edges, collapsedIds) && isNodeVisible(b, nodes, edges, collapsedIds);
}
