import { getDependencyEdgeColors } from "@/design-system/graph/theme/nodeAccentTheme";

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
  const colors = getDependencyEdgeColors();
  const rel = relType.toUpperCase();
  if (rel === "CALLS" || rel === "PERFORMS" || rel === "INVOKES") {
    return { color: colors.calls, label: "Calls", category: "calls" };
  }
  if (matchPrefix(rel, ["USES", "IMPORTS", "REFERENCES"])) {
    return { color: colors.uses, label: "Uses", category: "uses" };
  }
  if (matchPrefix(rel, ["READS"])) {
    return { color: colors.reads, label: "Reads", category: "reads" };
  }
  if (matchPrefix(rel, ["WRITES", "UPDATES", "DELETES"])) {
    return { color: colors.writes, label: "Writes", category: "writes" };
  }
  if (rel === "EXECUTES") {
    return { color: colors.executes, label: "Executes", category: "executes" };
  }
  if (matchPrefix(rel, ["INCLUDES", "CONTAINS", "DERIVED"])) {
    return { color: colors.includes, label: "Includes", category: "includes" };
  }
  return { color: colors.other, label: relType.replace(/_/g, " "), category: "other" };
}

export function edgeColor(relType: string): string {
  return getEdgeStyle(relType).color;
}

export function getLegendItems() {
  const colors = getDependencyEdgeColors();
  return [
    { key: "Calls", color: colors.calls },
    { key: "Uses", color: colors.uses },
    { key: "Reads", color: colors.reads },
    { key: "Writes", color: colors.writes },
    { key: "Executes", color: colors.executes },
    { key: "Includes", color: colors.includes },
  ] as const;
}

/** @deprecated use getEdgeStyle */
export { edgeColor as edgeColorLegacy };
