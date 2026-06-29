import {
  forceCenter,
  forceCollide,
  forceLink,
  forceManyBody,
  forceSimulation,
} from "d3-force";

import type { Edge, Node } from "@xyflow/react";

import { getNodeDimensions } from "./types";

interface SimNode extends Node {
  x?: number;
  y?: number;
  vx?: number;
  vy?: number;
}

export function forceLayout(nodes: Node[], edges: Edge[]): Promise<Node[]> {
  if (!nodes.length) return Promise.resolve(nodes);

  const simNodes: SimNode[] = nodes.map((n) => ({
    ...n,
    x: n.position.x || Math.random() * 400,
    y: n.position.y || Math.random() * 400,
  }));

  const links = edges.map((e) => ({ source: e.source, target: e.target }));

  const sim = forceSimulation(simNodes)
    .force(
      "link",
      forceLink(links)
        .id((d) => (d as SimNode).id)
        .distance(120)
        .strength(0.4),
    )
    .force("charge", forceManyBody().strength(-400))
    .force(
      "collide",
      forceCollide<SimNode>().radius((d) => {
        const { width, height } = getNodeDimensions(d);
        return Math.max(width, height) / 2 + 24;
      }),
    )
    .force("center", forceCenter(0, 0))
    .stop();

  for (let i = 0; i < 300; i += 1) sim.tick();

  return Promise.resolve(
    simNodes.map((n) => ({
      ...n,
      position: { x: n.x ?? 0, y: n.y ?? 0 },
    })),
  );
}
