import { BaseEdge, EdgeLabelRenderer, getBezierPath, type EdgeProps } from "@xyflow/react";

import type { JclFlowEdgeData } from "../types";

export function JclFlowEdge({
  id,
  sourceX,
  sourceY,
  targetX,
  targetY,
  sourcePosition,
  targetPosition,
  data,
  selected,
}: EdgeProps) {
  const d = data as JclFlowEdgeData | undefined;
  const [path, labelX, labelY] = getBezierPath({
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
        id={id}
        path={path}
        style={{
          stroke: d?.stroke ?? "#52525b",
          strokeWidth: selected ? 2.5 : 2,
          strokeDasharray: d?.dashed ? "6 4" : undefined,
        }}
      />
      {d?.label && (
        <EdgeLabelRenderer>
          <div
            className="pointer-events-none absolute rounded border border-overlay-strong bg-surface-card/90 px-1 py-0.5 text-[9px] font-medium"
            style={{
              color: d.labelColor ?? "var(--cx-muted)",
              transform: `translate(-50%, -50%) translate(${labelX}px, ${labelY}px)`,
            }}
          >
            {d.label}
          </div>
        </EdgeLabelRenderer>
      )}
    </>
  );
}

export const jclEdgeTypes = { jclFlow: JclFlowEdge };
