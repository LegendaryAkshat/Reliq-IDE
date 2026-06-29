import { useCallback } from "react";
import { useReactFlow } from "@xyflow/react";

import { useGraphStore, type GraphViewSnapshot } from "@/stores/graphStore";

export function useGraphHistory() {
  const pushHistory = useGraphStore((s) => s.pushHistory);
  const { getViewport, setViewport } = useReactFlow();

  const snapshot = useCallback(() => {
    const vp = getViewport();
    const { layoutKind, selectedNodeIds, focusMode } = useGraphStore.getState();
    pushHistory({ viewport: vp, layoutKind, selectedNodeIds, focusMode });
  }, [getViewport, pushHistory]);

  const applySnapshot = useCallback(
    (snap: GraphViewSnapshot) => {
      setViewport(snap.viewport, { duration: 400 });
      useGraphStore.getState().setLayoutKind(snap.layoutKind);
      useGraphStore.getState().setSelectedNodeIds(snap.selectedNodeIds);
      useGraphStore.getState().setFocusMode(snap.focusMode);
    },
    [setViewport],
  );

  const undo = useCallback(() => {
    const snap = useGraphStore.getState().undo();
    if (snap) applySnapshot(snap);
  }, [applySnapshot]);

  const redo = useCallback(() => {
    const snap = useGraphStore.getState().redo();
    if (snap) applySnapshot(snap);
  }, [applySnapshot]);

  return { snapshot, undo, redo };
}
