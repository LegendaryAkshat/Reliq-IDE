import type { Edge, Node } from "@xyflow/react";

import type { LayoutKind } from "@/stores/graphStore";

export interface LayoutOptions {
  kind: LayoutKind;
  centerNodeId?: string;
}

export interface PositionedGraph {
  nodes: Node[];
  edges: Edge[];
}

export const DEFAULT_NODE_WIDTH = 180;
export const DEFAULT_NODE_HEIGHT = 64;

export function getNodeDimensions(node: Node): { width: number; height: number } {
  const w = (node.measured?.width ?? node.width ?? DEFAULT_NODE_WIDTH) as number;
  const h = (node.measured?.height ?? node.height ?? DEFAULT_NODE_HEIGHT) as number;
  return { width: w || DEFAULT_NODE_WIDTH, height: h || DEFAULT_NODE_HEIGHT };
}
