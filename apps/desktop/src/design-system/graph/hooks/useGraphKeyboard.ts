import { useEffect } from "react";

import { useReactFlow } from "@xyflow/react";

import { useGraphStore } from "@/stores/graphStore";

export function useGraphKeyboard(enabled = true) {
  const setFullscreen = useGraphStore((s) => s.setFullscreen);
  const clearSelection = useGraphStore((s) => s.clearSelection);
  const clearHighlight = useGraphStore((s) => s.clearHighlight);
  const { getNodes, setNodes } = useReactFlow();

  useEffect(() => {
    if (!enabled) return;

    const onKeyDown = (e: KeyboardEvent) => {
      const target = e.target as HTMLElement;
      if (target.tagName === "INPUT" || target.tagName === "TEXTAREA" || target.isContentEditable) return;

      if (e.key === "Escape") {
        setFullscreen(false);
        clearSelection();
        clearHighlight();
      }
      if ((e.ctrlKey || e.metaKey) && e.key === "a") {
        e.preventDefault();
        const ids = getNodes().map((n) => n.id);
        useGraphStore.getState().setSelectedNodeIds(ids);
        setNodes((nodes) => nodes.map((n) => ({ ...n, selected: true })));
      }
    };

    window.addEventListener("keydown", onKeyDown);
    return () => {
      window.removeEventListener("keydown", onKeyDown);
    };
  }, [enabled, setFullscreen, clearSelection, clearHighlight, getNodes, setNodes]);
}
