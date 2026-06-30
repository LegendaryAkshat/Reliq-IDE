import { useCallback } from "react";

import { getNodesBounds, getViewportForBounds, useReactFlow } from "@xyflow/react";
import { toPng } from "html-to-image";

import { getGraphExportBackground, readCssVar } from "@/lib/graphTheme";

import type { GraphPayload } from "../utils/graphTransform";

export function useGraphExport(data?: GraphPayload) {
  const { getNodes } = useReactFlow();

  const exportJson = useCallback(() => {
    if (!data) return null;
    const blob = new Blob([JSON.stringify(data, null, 2)], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `dependency-graph-${data.center?.name ?? "export"}.json`;
    a.click();
    URL.revokeObjectURL(url);
    return true;
  }, [data]);

  const exportPng = useCallback(async () => {
    const viewport = document.querySelector(".react-flow__viewport") as HTMLElement | null;
    if (!viewport) return false;
    const dataUrl = await toPng(viewport, {
      backgroundColor: getGraphExportBackground(),
      pixelRatio: 2,
    });
    const a = document.createElement("a");
    a.href = dataUrl;
    a.download = `dependency-graph-${data?.center?.name ?? "export"}.png`;
    a.click();
    return true;
  }, [data]);

  const exportSvg = useCallback(() => {
    const nodes = getNodes();
    if (!nodes.length) return false;
    const bg = getGraphExportBackground();
    const nodeFill = readCssVar("--surface-raised", "#222120");
    const textFill = readCssVar("--cx-text", "#e8ecf4");
    const stroke = readCssVar("--graph-node-border", "#52525b");
    const bounds = getNodesBounds(nodes);
    const vp = getViewportForBounds(bounds, bounds.width + 100, bounds.height + 100, 0.05, 2, 0.2);
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${bounds.width + 100}" height="${bounds.height + 100}" viewBox="0 0 ${bounds.width + 100} ${bounds.height + 100}">
      <rect width="100%" height="100%" fill="${bg}"/>
      <g transform="translate(${vp.x},${vp.y}) scale(${vp.zoom})">
        ${nodes.map((n) => `<rect x="${n.position.x}" y="${n.position.y}" width="160" height="56" rx="8" fill="${nodeFill}" stroke="${stroke}" stroke-width="1"/>
        <text x="${n.position.x + 8}" y="${n.position.y + 32}" fill="${textFill}" font-size="11">${(n.data as { label?: string }).label ?? n.id}</text>`).join("")}
      </g>
    </svg>`;
    const blob = new Blob([svg], { type: "image/svg+xml" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `dependency-graph-${data?.center?.name ?? "export"}.svg`;
    a.click();
    URL.revokeObjectURL(url);
    return true;
  }, [getNodes, data]);

  return { exportJson, exportPng, exportSvg };
}
