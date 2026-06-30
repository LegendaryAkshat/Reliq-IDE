import type { CobolFlowGraph } from "@/api/client";

export type { CobolFlowGraph };

export interface CobolFlowFilters {
  showCopy: boolean;
  showFile: boolean;
  showDb2: boolean;
  showCics: boolean;
  showCalled: boolean;
  showFlow: boolean;
  showPerform: boolean;
  showGoto: boolean;
  showResEdges: boolean;
  showCopyEdges: boolean;
  showSectionLabels: boolean;
}

export const DEFAULT_COBOL_FILTERS: CobolFlowFilters = {
  showCopy: true,
  showFile: true,
  showDb2: true,
  showCics: true,
  showCalled: true,
  showFlow: true,
  showPerform: true,
  showGoto: true,
  showResEdges: true,
  showCopyEdges: true,
  showSectionLabels: true,
};

export interface CobolFlowNodeData {
  label: string;
  detail?: string;
  cat: "para" | "res";
  type: string;
  shape: string;
  sub?: string;
  line?: number;
  accent: string;
  fill: string;
  stroke: string;
  textColor: string;
  subColor: string;
  hidden?: boolean;
  [key: string]: unknown;
}

export interface CobolFlowEdgeData {
  kind: string;
  stroke: string;
  dashed?: boolean;
  label?: string;
  hidden?: boolean;
  [key: string]: unknown;
}

export type CobolFlowZoneKind =
  | "copyPanel"
  | "procedureColumn"
  | "sectionBand"
  | "resourceHeader"
  | "columnSeparator";

export interface CobolFlowZoneData {
  zoneKind: CobolFlowZoneKind;
  label?: string;
  [key: string]: unknown;
}
