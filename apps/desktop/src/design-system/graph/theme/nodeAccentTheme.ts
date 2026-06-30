import { readCssVar } from "@/lib/graphTheme";

export type GraphAccentToken =
  | "--graph-accent-program"
  | "--graph-accent-step"
  | "--graph-accent-job"
  | "--graph-accent-utility"
  | "--graph-accent-input"
  | "--graph-accent-control"
  | "--graph-accent-database"
  | "--graph-accent-proc"
  | "--graph-accent-output"
  | "--graph-accent-copy"
  | "--graph-accent-cics"
  | "--graph-accent-end"
  | "--graph-accent-default";

export interface GraphNodeSurface {
  fill: string;
  text: string;
  subtext: string;
  border: string;
  shadow: string;
}

export interface GraphNodeStyle extends GraphNodeSurface {
  accent: string;
}

export function readAccent(token: GraphAccentToken, fallback = "#768390"): string {
  return readCssVar(token, fallback);
}

export function getGraphNodeSurface(): GraphNodeSurface {
  return {
    fill: readCssVar("--graph-node-fill", "#1c1b1a"),
    text: readCssVar("--graph-node-text", "#fafafa"),
    subtext: readCssVar("--graph-node-subtext", "#a1a1aa"),
    border: readCssVar("--graph-node-border", "rgba(255,255,255,0.08)"),
    shadow: readCssVar("--graph-node-shadow", "0 2px 8px rgba(0,0,0,0.35)"),
  };
}

export function resolveGraphNodeStyle(accentToken: GraphAccentToken): GraphNodeStyle {
  const surface = getGraphNodeSurface();
  return {
    ...surface,
    accent: readAccent(accentToken),
  };
}

const JCL_TYPE_ACCENT: Record<string, GraphAccentToken> = {
  Job: "--graph-accent-job",
  JOB: "--graph-accent-job",
  Step: "--graph-accent-step",
  STEP: "--graph-accent-step",
  Program: "--graph-accent-program",
  PROGRAM: "--graph-accent-program",
  Utility: "--graph-accent-utility",
  UTILITY: "--graph-accent-utility",
  PROC: "--graph-accent-proc",
  PROC_GROUP: "--graph-accent-proc",
  Dataset: "--graph-accent-input",
  DATASET: "--graph-accent-input",
  GDG: "--graph-accent-input",
  InputFeed: "--graph-accent-input",
  DD: "--graph-accent-control",
  DDDummy: "--graph-accent-control",
  DDSysout: "--graph-accent-control",
  DDInstream: "--graph-accent-control",
  DDDataset: "--graph-accent-control",
  Instream: "--graph-accent-control",
  CONTROL_STREAM: "--graph-accent-control",
  SQL: "--graph-accent-database",
  DB2_TABLE: "--graph-accent-database",
  Db2Table: "--graph-accent-database",
  PSB: "--graph-accent-database",
  DBD: "--graph-accent-database",
  LogOutput: "--graph-accent-output",
  LOG_OUTPUT: "--graph-accent-output",
  OutputFeed: "--graph-accent-output",
  DeleteOperation: "--graph-accent-output",
  DELETE_OPERATION: "--graph-accent-output",
  Library: "--graph-accent-input",
  LIBRARY: "--graph-accent-input",
  LoadLibrary: "--graph-accent-input",
  End: "--graph-accent-end",
  END: "--graph-accent-end",
};

export function resolveJclAccent(type: string): GraphNodeStyle {
  const token = JCL_TYPE_ACCENT[type] ?? JCL_TYPE_ACCENT[type.toUpperCase()] ?? "--graph-accent-default";
  return resolveGraphNodeStyle(token);
}

export function resolveCobolAccent(cat: string, type: string, shape: string): GraphNodeStyle {
  if (cat === "res") {
    if (shape === "copy" || type === "copy") return resolveGraphNodeStyle("--graph-accent-copy");
    if (type === "file") return resolveGraphNodeStyle("--graph-accent-input");
    if (type === "db2") return resolveGraphNodeStyle("--graph-accent-database");
    if (type === "cics") return resolveGraphNodeStyle("--graph-accent-cics");
    if (type === "called") return resolveGraphNodeStyle("--graph-accent-program");
    return resolveGraphNodeStyle("--graph-accent-input");
  }
  if (shape === "decision" || type === "decision") return resolveGraphNodeStyle("--graph-accent-step");
  if (type === "entry") return resolveGraphNodeStyle("--graph-accent-end");
  if (type === "terminal") return resolveGraphNodeStyle("--graph-accent-proc");
  if (type === "error") return resolveGraphNodeStyle("--graph-accent-utility");
  return resolveGraphNodeStyle("--graph-accent-step");
}

const DEP_KIND_ACCENT: Record<string, GraphAccentToken> = {
  program: "--graph-accent-program",
  called_program: "--graph-accent-program",
  paragraph: "--graph-accent-step",
  copybook: "--graph-accent-copy",
  table: "--graph-accent-database",
  sql_include: "--graph-accent-database",
  dataset: "--graph-accent-input",
  file: "--graph-accent-input",
  data_file: "--graph-accent-input",
  variable: "--graph-accent-control",
  business_rule: "--graph-accent-proc",
  jcl_job: "--graph-accent-job",
  jcl_step: "--graph-accent-step",
  jcl_proc: "--graph-accent-proc",
  cics_transaction: "--graph-accent-cics",
  cics_resource: "--graph-accent-cics",
  mq: "--graph-accent-utility",
  api: "--graph-accent-input",
  cluster: "--graph-accent-default",
};

export function resolveDependencyAccent(kind: string): string {
  const token = DEP_KIND_ACCENT[kind] ?? "--graph-accent-default";
  return readAccent(token);
}

export function getJclEdgeColors() {
  return {
    edgeInput: readCssVar("--graph-edge-input", "#0ea5e9"),
    edgeInputLabel: readCssVar("--graph-edge-input-label", "#38bdf8"),
    edgeOutput: readCssVar("--graph-edge-output", "#eab308"),
    edgeOutputLabel: readCssVar("--graph-edge-output-label", "#fbbf24"),
    edgeExec: readCssVar("--graph-edge-exec", "#22c55e"),
    edgeExecLabel: readCssVar("--graph-edge-exec-label", "#4ade80"),
  };
}

export function getDependencyEdgeColors() {
  return {
    calls: readCssVar("--graph-edge-calls", "#3b82f6"),
    uses: readCssVar("--graph-edge-uses", "#ca8a04"),
    reads: readCssVar("--graph-edge-reads", "#9333ea"),
    writes: readCssVar("--graph-edge-writes", "#dc2626"),
    executes: readCssVar("--color-interactive", "#0ea5e9"),
    includes: readCssVar("--graph-edge-includes", "#737373"),
    other: readCssVar("--graph-edge-flow", "#52525b"),
  };
}
