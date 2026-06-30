import { MiniMap, useReactFlow } from "@xyflow/react";

import { cn } from "@/lib/utils";
import { getGraphMinimapMask } from "@/lib/graphTheme";
import { useGraphStore } from "@/stores/graphStore";

import { getNodeTheme } from "../nodes/nodeTheme";

export function GraphMinimap() {
  const showMinimap = useGraphStore((s) => s.showMinimap);
  const { setCenter, getZoom } = useReactFlow();

  if (!showMinimap) return null;

  return (
    <div className="graph-minimap glass-panel absolute bottom-4 right-4 z-10 overflow-hidden rounded-xl shadow-elevation-3">
      <MiniMap
        className="!relative !m-0 !h-[120px] !w-[180px] !border-0 !bg-transparent"
        nodeColor={(n) => getNodeTheme((n.data as { kind?: string }).kind ?? "").accent}
        maskColor={getGraphMinimapMask()}
        onClick={(_, pos) => {
          setCenter(pos.x, pos.y, { zoom: getZoom(), duration: 300 });
        }}
        pannable
        zoomable
      />
    </div>
  );
}

export function GraphMinimapToggle({ className }: { className?: string }) {
  const show = useGraphStore((s) => s.showMinimap);
  return (
    <span className={cn("text-[10px] text-cx-muted", className)}>
      {show ? "Minimap on" : "Minimap off"}
    </span>
  );
}
