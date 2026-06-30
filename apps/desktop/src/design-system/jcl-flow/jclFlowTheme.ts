import type { JclFlowEdgePayload } from "@/api/client";
import { getJclEdgeColors } from "@/design-system/graph/theme/nodeAccentTheme";

export { resolveJclAccent } from "@/design-system/graph/theme/nodeAccentTheme";

export function getJclEdgeTheme(edge: JclFlowEdgePayload) {
  const ui = getJclEdgeColors();
  const kind = edge.kind ?? "exec";
  if (kind === "input") {
    return { stroke: ui.edgeInput, labelColor: ui.edgeInputLabel, dashed: edge.dashed ?? false };
  }
  if (kind === "output") {
    return { stroke: ui.edgeOutput, labelColor: ui.edgeOutputLabel, dashed: edge.dashed ?? false };
  }
  return { stroke: ui.edgeExec, labelColor: ui.edgeExecLabel, dashed: edge.dashed ?? edge.role === "skip" };
}

export function getJclEdgeLegendColors() {
  const ui = getJclEdgeColors();
  return [
    { key: "Input", color: ui.edgeInput },
    { key: "Execution", color: ui.edgeExec },
    { key: "Output", color: ui.edgeOutput },
  ] as const;
}
