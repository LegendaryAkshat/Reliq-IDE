/** Edge types shown in Guide projection (matches Rust subgraph). */
export const GUIDE_EDGE_TYPES = new Set([
  "CALLS",
  "EXECUTES",
  "USES_COPYBOOK",
  "PERFORMS",
]);

/** I/O lens — file and table data-flow edges plus core call edges. */
export const IO_EDGE_TYPES = new Set([
  "READS_FILE",
  "WRITES_FILE",
  "READS_TABLE",
  "WRITES_TABLE",
  "UPDATES_TABLE",
  "DELETES_TABLE",
  "CALLS",
  "EXECUTES",
  "USES_COPYBOOK",
  "PERFORMS",
]);

/** Edge priority for display / client-side hints (matches Rust ranking weights). */
export const EDGE_PRIORITY: Record<string, number> = {
  CALLS: 1.0,
  EXECUTES: 1.0,
  USES_COPYBOOK: 0.75,
  PERFORMS: 0.75,
  READS_TABLE: 0.5,
  WRITES_TABLE: 0.5,
  UPDATES_TABLE: 0.5,
  DELETES_TABLE: 0.5,
  READS_FILE: 0.45,
  WRITES_FILE: 0.45,
  INCLUDES: 0.35,
  FEEDS_INTO: 0.55,
};

export const DEFAULT_EXPAND_BUDGET = 12;

export type GraphProjection = "guide" | "expert" | "io";

/** Whether an edge type is visible for the given projection. */
export function edgeAllowedForProjection(
  relType: string,
  projection: GraphProjection,
): boolean {
  if (projection === "guide") return GUIDE_EDGE_TYPES.has(relType);
  if (projection === "io") return IO_EDGE_TYPES.has(relType);
  return (
    GUIDE_EDGE_TYPES.has(relType) ||
    IO_EDGE_TYPES.has(relType) ||
    relType === "INCLUDES" ||
    relType === "FEEDS_INTO"
  );
}
