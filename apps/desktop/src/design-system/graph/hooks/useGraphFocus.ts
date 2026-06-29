import { useCallback } from "react";

import type { Edge } from "@xyflow/react";

import { useGraphStore } from "@/stores/graphStore";

import { computeFadedNodes, computePathHighlight } from "../utils/pathHighlight";

export function useGraphFocus() {
  const setHighlight = useGraphStore((s) => s.setHighlight);
  const clearHighlight = useGraphStore((s) => s.clearHighlight);

  const focusNode = useCallback(
    (nodeId: string, allNodeIds: string[], edges: Edge[]) => {
      const { nodeIds, edgeIds } = computePathHighlight(nodeId, edges);
      const faded = computeFadedNodes(allNodeIds, nodeIds);
      setHighlight(nodeIds, edgeIds, faded);
    },
    [setHighlight],
  );

  const clearFocus = useCallback(() => {
    clearHighlight();
  }, [clearHighlight]);

  return { focusNode, clearFocus };
}
