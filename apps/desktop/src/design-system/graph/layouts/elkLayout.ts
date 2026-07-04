import ELK from "elkjs/lib/elk.bundled.js";

import type { Edge, Node } from "@xyflow/react";

import { getNodeDimensions } from "./types";

const elk = new ELK();

export async function elkLayout(nodes: Node[], edges: Edge[], direction: "DOWN" | "RIGHT"): Promise<Node[]> {
  if (!nodes.length) return nodes;

  const graph = {
    id: "root",
    layoutOptions: {
      "elk.algorithm": "layered",
      "elk.direction": direction,
      "elk.spacing.nodeNode": "100",
      "elk.layered.spacing.nodeNodeBetweenLayers": "140",
      "elk.layered.nodePlacement.strategy": "NETWORK_SIMPLEX",
    },
    children: nodes.map((n) => {
      const { width, height } = getNodeDimensions(n);
      return { id: n.id, width, height };
    }),
    edges: edges.map((e) => ({ id: e.id, sources: [e.source], targets: [e.target] })),
  };

  const layouted = await elk.layout(graph);
  const posMap = new Map(layouted.children?.map((c) => [c.id, c]) ?? []);

  return nodes.map((n) => {
    const laid = posMap.get(n.id);
    return laid
      ? { ...n, position: { x: laid.x ?? 0, y: laid.y ?? 0 } }
      : n;
  });
}
