import type { Node } from "@xyflow/react";

import type { SwimlaneSection, SwimlaneZoneData } from "./types";

const SWIMLANE_PAD = 10;

export function computeSwimlaneCanvasHeight(flowNodes: Node[], baseH = 400): number {
  let maxBottom = baseH;
  for (const node of flowNodes) {
    if (node.hidden) continue;
    const h = typeof node.style?.height === "number" ? node.style.height : 64;
    maxBottom = Math.max(maxBottom, node.position.y + h);
  }
  return maxBottom + 40;
}

export function buildSwimlaneZones(sections: SwimlaneSection[] | undefined, canvasH: number): Node<SwimlaneZoneData>[] {
  if (!sections?.length) return [];

  return sections.map((section) => ({
    id: `swimlane:${section.id}`,
    type: "swimlaneZone",
    position: { x: section.x - SWIMLANE_PAD, y: 0 },
    style: { width: section.w + SWIMLANE_PAD * 2, height: canvasH },
    draggable: false,
    selectable: false,
    focusable: false,
    connectable: false,
    zIndex: -1,
    data: { label: section.label },
  }));
}
