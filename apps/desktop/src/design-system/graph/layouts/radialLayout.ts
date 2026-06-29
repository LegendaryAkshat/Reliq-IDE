import { hierarchy, tree } from "d3-hierarchy";

import type { Edge, Node } from "@xyflow/react";

import { DEFAULT_NODE_HEIGHT, DEFAULT_NODE_WIDTH } from "./types";

function buildAdjacency(edges: Edge[]): Map<string, string[]> {
  const adj = new Map<string, string[]>();
  for (const e of edges) {
    if (!adj.has(e.source)) adj.set(e.source, []);
    adj.get(e.source)!.push(e.target);
    if (!adj.has(e.target)) adj.set(e.target, []);
    adj.get(e.target)!.push(e.source);
  }
  return adj;
}

interface TreeNode {
  id: string;
  children: TreeNode[];
}

export function radialLayout(nodes: Node[], edges: Edge[], centerNodeId?: string): Node[] {
  if (nodes.length <= 1) {
    return nodes.map((n) => ({ ...n, position: { x: 0, y: 0 } }));
  }

  const centerId = centerNodeId ?? nodes.find((n) => (n.data as { is_center?: boolean }).is_center)?.id ?? nodes[0].id;
  const adj = buildAdjacency(edges);
  const visited = new Set<string>();
  const parentMap = new Map<string, string>();

  const queue = [centerId];
  visited.add(centerId);
  while (queue.length) {
    const cur = queue.shift()!;
    for (const nb of adj.get(cur) ?? []) {
      if (!visited.has(nb)) {
        visited.add(nb);
        parentMap.set(nb, cur);
        queue.push(nb);
      }
    }
  }

  const rootData: TreeNode = { id: centerId, children: [] };
  const nodeMap = new Map<string, TreeNode>();
  nodeMap.set(centerId, rootData);

  for (const n of nodes) {
    if (n.id === centerId) continue;
    nodeMap.set(n.id, { id: n.id, children: [] });
  }

  for (const [child, parent] of parentMap) {
    nodeMap.get(parent)?.children.push(nodeMap.get(child)!);
  }

  const root = hierarchy(rootData);
  const layout = tree<TreeNode>().size([2 * Math.PI, Math.max(200, nodes.length * 18)]);
  layout(root);

  const posById = new Map<string, { x: number; y: number }>();
  root.each((d) => {
    const angle = d.x ?? 0;
    const radius = d.y ?? 0;
    posById.set(d.data.id, {
      x: Math.cos(angle - Math.PI / 2) * radius,
      y: Math.sin(angle - Math.PI / 2) * radius,
    });
  });

  let orphanIdx = 0;
  return nodes.map((n) => {
    const pos = posById.get(n.id);
    if (pos) {
      return { ...n, position: { x: pos.x - DEFAULT_NODE_WIDTH / 2, y: pos.y - DEFAULT_NODE_HEIGHT / 2 } };
    }
    orphanIdx += 1;
    return { ...n, position: { x: 400 + orphanIdx * 40, y: 400 + orphanIdx * 30 } };
  });
}
