export interface SwimlaneColumnDef {
  id: string;
  label: string;
}

export const SWIMLANE_COLUMN_ORDER: SwimlaneColumnDef[] = [
  { id: "inputs", label: "INPUTS" },
  { id: "db", label: "DB OBJECTS" },
  { id: "control", label: "CONTROL" },
  { id: "jcl", label: "JCL" },
  { id: "programs", label: "PROGRAMS" },
  { id: "copybooks", label: "COPYBOOKS" },
  { id: "cics", label: "CICS" },
  { id: "integration", label: "INTEGRATION" },
  { id: "other", label: "OTHER" },
];

const KIND_TO_COLUMN: Record<string, string> = {
  dataset: "inputs",
  file: "inputs",
  data_file: "inputs",
  table: "db",
  sql_include: "db",
  variable: "control",
  business_rule: "control",
  jcl_job: "jcl",
  jcl_step: "jcl",
  jcl_proc: "jcl",
  program: "programs",
  called_program: "programs",
  paragraph: "programs",
  copybook: "copybooks",
  cics_transaction: "cics",
  cics_resource: "cics",
  mq: "integration",
  api: "integration",
  cluster: "other",
};

export function getColumnForKind(kind: string): string {
  return KIND_TO_COLUMN[kind] ?? "other";
}

export function labelForColumnId(id: string): string {
  return SWIMLANE_COLUMN_ORDER.find((c) => c.id === id)?.label ?? id.toUpperCase();
}
