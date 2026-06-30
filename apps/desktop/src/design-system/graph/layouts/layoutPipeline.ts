import type { Edge, Node } from "@xyflow/react";

import type { LayoutKind } from "@/stores/graphStore";

import { columnStackLayout } from "./columnStackLayout";
import { dagreLayout } from "./dagreLayout";
import { elkLayout } from "./elkLayout";
import { forceLayout } from "./forceLayout";
import { radialLayout } from "./radialLayout";
import type { LayoutOptions } from "./types";

const WORKER_THRESHOLD = 200;

export async function runLayout(
  nodes: Node[],
  edges: Edge[],
  options: LayoutOptions,
): Promise<Node[]> {
  const { kind, centerNodeId } = options;

  if (nodes.length > WORKER_THRESHOLD) {
    try {
      const { runLayoutInWorker } = await import("./layoutWorker");
      return runLayoutInWorker(nodes, edges, options);
    } catch {
      // fall through to main thread
    }
  }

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

export function layoutKindLabel(kind: LayoutKind): string {
  const labels: Record<LayoutKind, string> = {
    swimlane: "Swimlanes",
    vertical: "Vertical",
    horizontal: "Horizontal",
    radial: "Radial",
    force: "Force Directed",
  };
  return labels[kind];
}
