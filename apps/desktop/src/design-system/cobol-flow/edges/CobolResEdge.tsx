import { BaseEdge, type EdgeProps } from "@xyflow/react";

import type { CobolFlowEdgeData } from "../types";

interface RouteZone {
  rightGutterLeft: number;
}

function rightGutterX(corridor: number, routeZone: RouteZone, corridorGap: number): number {
  const gap = corridorGap || 10;
  return routeZone.rightGutterLeft + corridor * gap;
}

function buildResPath(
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

  const corridor = (d?.corridor as number | undefined) ?? 0;
  const corridorGap = (d?.corridorGap as number | undefined) ?? 10;
  const cx = rightGutterX(corridor, routeZone, corridorGap);
  const exitY = sourceY + ((corridor % 5) - 2) * 3;
  return `M ${sourceX},${exitY} L ${cx},${exitY} L ${cx},${targetY} L ${targetX},${targetY}`;
}

export function CobolResEdge({ id, sourceX, sourceY, targetX, targetY, data, selected }: EdgeProps) {
  const d = data as CobolFlowEdgeData | undefined;
  const path = buildResPath(sourceX, sourceY, targetX, targetY, d);

  return (
    <BaseEdge
      id={id}
      path={path}
      style={{
        stroke: d?.stroke ?? "#64748b",
        strokeWidth: selected ? 2.5 : 1.5,
        strokeDasharray: "3 2",
      }}
    />
  );
}

export const cobolResEdgeTypes = { cobolRes: CobolResEdge };
