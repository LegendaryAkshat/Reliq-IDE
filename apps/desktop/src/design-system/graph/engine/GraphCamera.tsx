import { useCallback } from "react";

import { useReactFlow } from "@xyflow/react";

export function useGraphCamera() {
  const { fitView, setCenter, getNode, getZoom } = useReactFlow();

  const fitGraph = useCallback(
    (padding = 0.25) => {
      fitView({ padding, duration: 500 });
    },
    [fitView],
  );

  const centerGraph = useCallback(() => {
    fitView({ padding: 0.3, duration: 600 });
  }, [fitView]);

  const focusNode = useCallback(
    (nodeId: string, zoom = 1.2) => {
      const node = getNode(nodeId);
      if (!node) return;
      const w = (node.measured?.width ?? 180) / 2;
      const h = (node.measured?.height ?? 64) / 2;
      setCenter(node.position.x + w, node.position.y + h, { zoom: Math.max(getZoom(), zoom), duration: 500 });
    },
    [getNode, setCenter, getZoom],
  );

  const resetView = useCallback(() => {
    fitView({ padding: 0.25, duration: 400 });
  }, [fitView]);

  return { fitGraph, centerGraph, focusNode, resetView };
}
