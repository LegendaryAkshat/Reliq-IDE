import { BaseEdge, EdgeLabelRenderer, type EdgeProps } from "@xyflow/react";

import type { CobolFlowEdgeData } from "../types";

interface RouteZone {
  leftGutterLeft: number;
  leftGutterRight: number;
  labelLaneRight?: number;
}

function leftGutterX(
  corridor: number,
  routeZone: RouteZone,
  corridorGap: number,
  leftCorridorCols: number,
): number {
  const gap = corridorGap || 10;
  const cols = Math.max(1, leftCorridorCols || 8);
  const zoneW = Math.max(gap, routeZone.leftGutterRight - routeZone.leftGutterLeft);
  const step = zoneW / (cols + 1);
  const idx = corridor % cols;
  let x = routeZone.leftGutterRight - step * (1 + idx);
  x = Math.max(routeZone.leftGutterLeft, Math.min(x, routeZone.leftGutterRight));
  if (routeZone.labelLaneRight != null) {
    x = Math.max(x, routeZone.labelLaneRight + 4);
  }
  return x;
}

function buildCopyPath(
  sourceX: number,
  sourceY: number,
  targetX: number,
  targetY: number,
  d: CobolFlowEdgeData | undefined,
): string {
  const routeZone = d?.routeZone as RouteZone | undefined;
  if (!routeZone) {
    const midX = (sourceX + targetX) / 2;
    return `M ${sourceX},${sourceY} L ${midX},${sourceY} L ${midX},${targetY} L ${targetX},${targetY}`;
  }
  const cx = leftGutterX(
    (d?.corridor as number | undefined) ?? 0,
    routeZone,
    (d?.corridorGap as number | undefined) ?? 10,
    (d?.leftCorridorCols as number | undefined) ?? 8,
  );
  return `M ${sourceX},${sourceY} L ${cx},${sourceY} L ${cx},${targetY} L ${targetX},${targetY}`;
}

export function CobolCopyEdge({ id, sourceX, sourceY, targetX, targetY, data, selected }: EdgeProps) {
  const d = data as CobolFlowEdgeData | undefined;
  const path = buildCopyPath(sourceX, sourceY, targetX, targetY, d);
  const labelX = (sourceX + targetX) / 2;
  const labelY = (sourceY + targetY) / 2;

  return (
    <>
      <BaseEdge
        id={id}
        path={path}
        style={{
          stroke: d?.stroke ?? "#a78bfa",
          strokeWidth: selected ? 2.5 : 1.5,
          strokeDasharray: "4 3",
        }}
      />
      {d?.label && (
        <EdgeLabelRenderer>
          <div
            className="pointer-events-none absolute rounded border border-violet-500/20 bg-surface-card/90 px-1 py-0.5 text-[9px] text-violet-300/80"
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

export const cobolCopyEdgeTypes = { cobolCopy: CobolCopyEdge };