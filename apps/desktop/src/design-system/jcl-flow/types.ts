import type { JclFlowGraph } from "@/api/client";

export type { JclFlowGraph };

export interface JclFlowFilters {
  showSections: boolean;
  showInputEdges: boolean;
  showOutputEdges: boolean;
  showExecEdges: boolean;
}

export const DEFAULT_JCL_FILTERS: JclFlowFilters = {
  showSections: true,
  showInputEdges: true,
  showOutputEdges: true,
  showExecEdges: true,
};

export interface JclFlowNodeData {
  label: string;
  nodeType: string;
  subtitle?: string;
  tooltip?: string;
  line?: number;
  file?: string;
  externalKey?: string;
  fill: string;
  stroke: string;
  textColor: string;
  subColor: string;
  borderColor?: string;
  hasChildren?: boolean;
  procGroupId?: string;
  collapsedY?: number;
  boxX?: number;
  boxY?: number;
  boxW?: number;
  boxH?: number;
  [key: string]: unknown;
}

export interface JclFlowEdgeData {
  kind: string;
  role?: string;
  stroke: string;
  labelColor: string;
  dashed?: boolean;
  label?: string;
  hidden?: boolean;
  [key: string]: unknown;
}

export type JclFlowZoneKind = "stepBand" | "procGroupBox";

export interface JclFlowZoneData {
  zoneKind: JclFlowZoneKind;
  label?: string;
  [key: string]: unknown;
}
