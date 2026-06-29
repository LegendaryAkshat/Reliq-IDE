export interface EdgeStyle {
  color: string;
  label: string;
  category: "calls" | "uses" | "reads" | "writes" | "executes" | "includes" | "other";
}

function matchPrefix(rel: string, prefixes: string[]): boolean {
  const upper = rel.toUpperCase();
  return prefixes.some((p) => upper.startsWith(p) || upper.includes(p));
}

export function getEdgeStyle(relType: string): EdgeStyle {
  const rel = relType.toUpperCase();
  if (rel === "CALLS" || rel === "PERFORMS" || rel === "INVOKES") {
    return { color: "#3b82f6", label: "Calls", category: "calls" };
  }
  if (matchPrefix(rel, ["USES", "IMPORTS", "REFERENCES"])) {
    return { color: "#eab308", label: "Uses", category: "uses" };
  }
  if (matchPrefix(rel, ["READS"])) {
    return { color: "#a855f7", label: "Reads", category: "reads" };
  }
  if (matchPrefix(rel, ["WRITES", "UPDATES", "DELETES"])) {
    return { color: "#ef4444", label: "Writes", category: "writes" };
  }
  if (rel === "EXECUTES") {
    return { color: "#22d3ee", label: "Executes", category: "executes" };
  }
  if (matchPrefix(rel, ["INCLUDES", "CONTAINS", "DERIVED"])) {
    return { color: "#9ca3af", label: "Includes", category: "includes" };
  }
  return { color: "#8b95a8", label: relType.replace(/_/g, " "), category: "other" };
}

export function edgeColor(relType: string): string {
  return getEdgeStyle(relType).color;
}

export const LEGEND_ITEMS = [
  { key: "Calls", color: "#3b82f6" },
  { key: "Uses", color: "#eab308" },
  { key: "Reads", color: "#a855f7" },
  { key: "Writes", color: "#ef4444" },
  { key: "Executes", color: "#22d3ee" },
  { key: "Includes", color: "#9ca3af" },
] as const;

/** @deprecated use getEdgeStyle */
export { edgeColor as edgeColorLegacy };
