import type { Edge, Node } from "@xyflow/react";

import { getColumnForKind, labelForColumnId, SWIMLANE_COLUMN_ORDER } from "../swimlanes/swimlaneColumns";
import type { SwimlaneSection } from "../swimlanes/types";

import { DEFAULT_NODE_HEIGHT, DEFAULT_NODE_WIDTH, getNodeDimensions } from "./types";

const COL_W = 240;
const COL_GAP = 48;
const ROW_GAP = 24;
const PAD_TOP = 48;
const PAD_LEFT = 24;

export interface ColumnStackLayoutResult {
  nodes: Node[];
  swimlanes: SwimlaneSection[];
}

export function columnStackLayout(nodes: Node[], _edges: Edge[]): ColumnStackLayoutResult {
  if (!nodes.length) return { nodes: [], swimlanes: [] };

  const grouped = new Map<string, Node[]>();
  for (const node of nodes) {
    const kind = (node.data as { kind?: string }).kind ?? "other";
    const colId = getColumnForKind(kind);
    if (!grouped.has(colId)) grouped.set(colId, []);
    grouped.get(colId)!.push(node);
  }

  const activeColumns = SWIMLANE_COLUMN_ORDER.filter((col) => {
    const items = grouped.get(col.id);
    return items && items.length > 0;
  });

  const swimlanes: SwimlaneSection[] = [];
  const positioned: Node[] = [];
  let x = PAD_LEFT;

  for (const colDef of activeColumns) {
    const colNodes = grouped.get(colDef.id)!;
    colNodes.sort((a, b) =>
      String((a.data as { label?: string }).label ?? a.id).localeCompare(
        String((b.data as { label?: string }).label ?? b.id),
      ),
    );

    swimlanes.push({
      id: colDef.id,
      label: labelForColumnId(colDef.id),
      x,
      w: COL_W,
    });

    let y = PAD_TOP;
    for (const node of colNodes) {
      const { width, height } = getNodeDimensions(node);
      const nodeW = width || DEFAULT_NODE_WIDTH;
      const nodeH = height || DEFAULT_NODE_HEIGHT;
      positioned.push({
        ...node,
        position: { x: x + Math.max(0, (COL_W - nodeW) / 2), y },
        style: { ...node.style, width: nodeW, height: nodeH },
      });
      y += nodeH + ROW_GAP;
    }

    x += COL_W + COL_GAP;
  }

  return { nodes: positioned, swimlanes };
}

export function computeColumnStackCanvasHeight(nodes: Node[], baseH = 400): number {
  let maxBottom = baseH;
  for (const node of nodes) {
    const h = typeof node.style?.height === "number" ? node.style.height : DEFAULT_NODE_HEIGHT;
    maxBottom = Math.max(maxBottom, node.position.y + h);
  }
  return maxBottom + 40;
}
