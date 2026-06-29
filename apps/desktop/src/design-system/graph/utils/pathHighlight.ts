import type { Edge } from "@xyflow/react";

export function computePathHighlight(
  nodeId: string,
  edges: Edge[],
): { nodeIds: Set<string>; edgeIds: Set<string> } {
  const nodeIds = new Set<string>([nodeId]);
  const edgeIds = new Set<string>();

  const incoming = new Map<string, Edge[]>();
  const outgoing = new Map<string, Edge[]>();

  for (const e of edges) {
    if (!incoming.has(e.target)) incoming.set(e.target, []);
    incoming.get(e.target)!.push(e);
    if (!outgoing.has(e.source)) outgoing.set(e.source, []);
    outgoing.get(e.source)!.push(e);
  }

  const inQueue = [nodeId];
  const inVisited = new Set<string>([nodeId]);
  while (inQueue.length) {
    const cur = inQueue.shift()!;
    for (const e of incoming.get(cur) ?? []) {
      edgeIds.add(e.id);
      if (!inVisited.has(e.source)) {
        inVisited.add(e.source);
        nodeIds.add(e.source);
        inQueue.push(e.source);
      }
    }
  }

  const outQueue = [nodeId];
  const outVisited = new Set<string>([nodeId]);
  while (outQueue.length) {
    const cur = outQueue.shift()!;
    for (const e of outgoing.get(cur) ?? []) {
      edgeIds.add(e.id);
      if (!outVisited.has(e.target)) {
        outVisited.add(e.target);
        nodeIds.add(e.target);
        outQueue.push(e.target);
      }
    }
  }

  return { nodeIds, edgeIds };
}

export function computeFadedNodes(allNodeIds: string[], highlighted: Set<string>): Set<string> {
  const faded = new Set<string>();
  for (const id of allNodeIds) {
    if (!highlighted.has(id)) faded.add(id);
  }
  return faded;
}
