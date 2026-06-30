import { BaseEdge, EdgeLabelRenderer, getSmoothStepPath, type EdgeProps } from "@xyflow/react";

import type { CobolFlowEdgeData } from "../types";

import { CobolCopyEdge } from "./CobolCopyEdge";
import { CobolResEdge } from "./CobolResEdge";

export function CobolFlowEdge({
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
  const d = data as CobolFlowEdgeData | undefined;
  const [path, labelX, labelY] = getSmoothStepPath({
    sourceX,
    sourceY,
    targetX,
    targetY,
    sourcePosition,
    targetPosition,
    borderRadius: 8,
  });

  return (
    <>
      <BaseEdge
        id={id}
        path={path}
        style={{
          stroke: d?.stroke ?? "#52525b",
          strokeWidth: selected ? 2.5 : 1.5,
          strokeDasharray: d?.dashed ? "6 4" : undefined,
        }}
      />
      {d?.label && (
        <EdgeLabelRenderer>
          <div
            className="pointer-events-none absolute rounded border border-overlay-strong bg-surface-card/90 px-1 py-0.5 text-[9px] text-cx-muted"
            style={{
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

export const cobolEdgeTypes = { cobolFlow: CobolFlowEdge, cobolCopy: CobolCopyEdge, cobolRes: CobolResEdge };
