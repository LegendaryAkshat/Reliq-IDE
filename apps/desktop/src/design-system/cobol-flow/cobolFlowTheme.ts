import type { CobolFlowEdgePayload, CobolFlowNodePayload } from "@/api/client";
import { resolveCobolAccent } from "@/design-system/graph/theme/nodeAccentTheme";
import { readCssVar } from "@/lib/graphTheme";

export interface CobolNodeTheme {
  accent: string;
  label: string;
  fill: string;
  stroke: string;
}

export interface CobolFlowPalette {
  nodeFill: string;
  nodeText: string;
  nodeSubtext: string;
  nodeBorder: string;
  edgeFlow: string;
  edgePerform: string;
  edgeGoto: string;
  edgeCopy: string;
  edgeResource: string;
}

export function getCobolFlowPalette(): CobolFlowPalette {
  return {
    nodeFill: readCssVar("--graph-node-fill", "#1c1b1a"),
    nodeText: readCssVar("--graph-node-text", "#fafafa"),
    nodeSubtext: readCssVar("--graph-node-subtext", "#a1a1aa"),
    nodeBorder: readCssVar("--graph-node-border", "rgba(255,255,255,0.08)"),
    edgeFlow: readCssVar("--graph-edge-flow", "#52525b"),
    edgePerform: readCssVar("--graph-edge-perform", "#0ea5e9"),
    edgeGoto: readCssVar("--graph-edge-goto", "#f97316"),
    edgeCopy: readCssVar("--graph-edge-copy", "#a78bfa"),
    edgeResource: readCssVar("--graph-edge-resource", "#64748b"),
  };
}

function accentLabelForNode(node: CobolFlowNodePayload): string {
  if (node.cat === "res") {
    if (node.shape === "copy" || node.type === "copy") return "Copybook";
    if (node.type === "file") return "File";
    if (node.type === "db2") return "DB2";
    if (node.type === "cics") return "CICS";
    if (node.type === "called") return "Called";
    return "File";
  }
  if (node.shape === "decision" || node.type === "decision") return "Decision";
  if (node.type === "entry") return "Entry";
  if (node.type === "terminal") return "Terminal";
  if (node.type === "error") return "Error";
  return "Process";
}

export function getCobolNodeTheme(node: CobolFlowNodePayload): CobolNodeTheme {
  const resolved = resolveCobolAccent(node.cat, node.type, node.shape);
  return {
    accent: resolved.accent,
    label: accentLabelForNode(node),
    fill: resolved.fill,
    stroke: resolved.accent,
  };
}

export function getCobolEdgeTheme(
  edge: CobolFlowEdgePayload,
  resAccent?: string,
): { stroke: string; dashed: boolean; label: string } {
  const palette = getCobolFlowPalette();
  if (edge.kind === "flow") return { stroke: palette.edgeFlow, dashed: false, label: "Sequential" };
  if (edge.kind === "perform") return { stroke: palette.edgePerform, dashed: true, label: "PERFORM" };
  if (edge.kind === "goto") return { stroke: palette.edgeGoto, dashed: true, label: "GO TO" };
  if (edge.kind === "copy") return { stroke: palette.edgeCopy, dashed: true, label: edge.label ?? "COPY" };
  const accent = resAccent ?? palette.edgeResource;
  return { stroke: `${accent}88`, dashed: false, label: "Resource" };
}

export const COBOL_NODE_LEGEND = [
  { key: "Process", token: "--graph-accent-step" as const },
  { key: "Entry", token: "--graph-accent-end" as const },
  { key: "Decision", token: "--graph-accent-step" as const },
  { key: "Terminal", token: "--graph-accent-proc" as const },
  { key: "Copybook", token: "--graph-accent-copy" as const },
  { key: "File", token: "--graph-accent-input" as const },
  { key: "DB2", token: "--graph-accent-database" as const },
  { key: "CICS", token: "--graph-accent-cics" as const },
] as const;

export const COBOL_EDGE_LEGEND = [
  { key: "Sequential", colorVar: "--graph-edge-flow", dashed: false },
  { key: "PERFORM", colorVar: "--graph-edge-perform", dashed: true },
  { key: "GO TO", colorVar: "--graph-edge-goto", dashed: true },
  { key: "Copybook", colorVar: "--graph-edge-copy", dashed: true },
  { key: "Resource", colorVar: "--graph-edge-resource", dashed: false },
] as const;

export function getCobolNodeLegendColors() {
  return COBOL_NODE_LEGEND.map((item) => ({
    key: item.key,
    color: readCssVar(item.token, "#768390"),
  }));
}
