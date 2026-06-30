import type { Edge, Node } from "@xyflow/react";

import type { LayoutOptions } from "./types";
import { columnStackLayout } from "./columnStackLayout";
import { dagreLayout } from "./dagreLayout";
import { elkLayout } from "./elkLayout";
import { forceLayout } from "./forceLayout";
import { radialLayout } from "./radialLayout";

/** Phase 1 stub: routes to main-thread layout. Phase 2 moves compute to Web Worker via Comlink. */
export async function runLayoutInWorker(
  nodes: Node[],
  edges: Edge[],
  options: LayoutOptions,
): Promise<Node[]> {
  const { kind, centerNodeId } = options;
  switch (kind) {
    case "swimlane": {
      const result = columnStackLayout(nodes, edges);
      return result.nodes;
    }
    case "horizontal":
      return elkLayout(nodes, edges, "RIGHT").catch(() => dagreLayout(nodes, edges, "LR"));
    case "vertical":
      return elkLayout(nodes, edges, "DOWN").catch(() => dagreLayout(nodes, edges, "TB"));
    case "radial":
      return radialLayout(nodes, edges, centerNodeId);
    case "force":
      return forceLayout(nodes, edges);
    default:
      return dagreLayout(nodes, edges, "TB");
  }
}
