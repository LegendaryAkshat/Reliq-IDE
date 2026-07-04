import dagre from "dagre";

import type { Edge, Node } from "@xyflow/react";

import { getNodeDimensions } from "./types";

export function dagreLayout(nodes: Node[], edges: Edge[], direction: "TB" | "LR"): Node[] {
  const g = new dagre.graphlib.Graph();
  g.setDefaultEdgeLabel(() => ({}));
  g.setGraph({ rankdir: direction, nodesep: 100, ranksep: 140, marginx: 48, marginy: 48 });

  nodes.forEach((n) => {
    const { width, height } = getNodeDimensions(n);
    g.setNode(n.id, { width, height });
  });
  edges.forEach((e) => g.setEdge(e.source, e.target));
  dagre.layout(g);

  return nodes.map((n) => {
    const pos = g.node(n.id);
    const { width, height } = getNodeDimensions(n);
    return {
      ...n,
      position: { x: pos.x - width / 2, y: pos.y - height / 2 },
    };
  });
}
