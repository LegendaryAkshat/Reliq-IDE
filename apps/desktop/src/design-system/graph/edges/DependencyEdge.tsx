import { BaseEdge, EdgeLabelRenderer, getBezierPath, type EdgeProps } from "@xyflow/react";

import { cn } from "@/lib/utils";
import { useSettingsStore } from "@/stores/settingsStore";

import { getEdgeStyle } from "./edgeTheme";

export interface GraphEdgeData {
  rel_type: string;
  faded?: boolean;
  highlighted?: boolean;
  showLabel?: boolean;
}

export function DependencyEdge({
  id,
  sourceX,
  sourceY,
  targetX,
  targetY,
  sourcePosition,
  targetPosition,
  data,
  label,
  markerEnd,
}: EdgeProps) {
  const d = (data ?? {}) as unknown as GraphEdgeData;
  const appTheme = useSettingsStore((s) => s.theme);
  const style = getEdgeStyle(d.rel_type ?? "");
  const [edgePath, labelX, labelY] = getBezierPath({
    sourceX,
    sourceY,
    targetX,
    targetY,
    sourcePosition,
    targetPosition,
  });

  return (
    <>
      <BaseEdge
        key={appTheme}
        id={id}
        path={edgePath}
        markerEnd={markerEnd}
        className={cn(
          "graph-edge",
          d.highlighted && "graph-edge-highlighted animated-edge",
          d.faded && "graph-edge-faded",
        )}
        style={{
          stroke: style.color,
          strokeWidth: d.highlighted ? 2.5 : 1.75,
          opacity: d.faded ? 0.12 : d.highlighted ? 1 : 0.75,
          filter: d.highlighted ? `drop-shadow(0 0 4px ${style.color})` : undefined,
        }}
      />
      {(d.showLabel ?? false) && label && (
        <EdgeLabelRenderer>
          <div
            className="edge-label nodrag nopan rounded bg-surface-card/95 px-1.5 py-0.5 text-[9px] text-cx-muted"
            style={{
              position: "absolute",
              transform: `translate(-50%, -50%) translate(${labelX}px, ${labelY}px)`,
              pointerEvents: "all",
            }}
          >
            {label}
          </div>
        </EdgeLabelRenderer>
      )}
    </>
  );
}

export const edgeTypes = { dependency: DependencyEdge };
