/** Entity kinds shown on the canvas in Guide View (high-level relationships only). */
export const GUIDE_VIEW_KINDS = [
  "program",
  "called_program",
  "copybook",
  "file",
  "data_file",
  "dataset",
  "table",
  "sql_include",
  "jcl_job",
  "jcl_step",
  "jcl_proc",
  "cics_transaction",
  "cics_resource",
] as const;

export const GUIDE_VIEW_MAX_NODES = 80;

export const GUIDE_CLUSTER_THRESHOLD = 60;

export const EXPERT_CLUSTER_THRESHOLD = 800;

/** Plain-language sidebar section titles keyed by subgraph group kind. */
export const GROUP_KIND_LABELS: Record<string, string> = {
  programs: "Programs",
  copybooks: "Copybooks",
  datasets: "Files & datasets",
  jobs: "Jobs that run it",
  db2: "Database objects",
  paragraph: "Internal paragraphs",
  paragraphs: "Internal paragraphs",
  variables: "Variables",
  jcl: "Batch jobs",
  other: "Other",
};

export function groupKindLabel(kind: string): string {
  return GROUP_KIND_LABELS[kind] ?? kind.replace(/_/g, " ");
}
