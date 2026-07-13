/** Edge types shown in Guide projection (matches Rust subgraph). */
export const GUIDE_EDGE_TYPES = new Set([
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
};

export const DEFAULT_EXPAND_BUDGET = 12;

export type GraphProjection = "guide" | "expert";
