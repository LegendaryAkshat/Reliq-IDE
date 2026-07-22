import type { SubgraphNode } from "@/api/client";
import type { ReferenceItem } from "@/design-system/ReferenceList";

export function parseEntityId(id: string): { kind: string; name: string } | null {
  const idx = id.indexOf(":");
  if (idx <= 0) return null;
  return { kind: id.slice(0, idx), name: id.slice(idx + 1) };
}

export function resolveEntityRef(
  id: string,
  nodes: SubgraphNode[] | undefined,
): { id: string; kind: string; name: string } {
  const found = nodes?.find((n) => n.id === id);
  if (found) return { id: found.id, kind: found.kind, name: found.name };
  const parsed = parseEntityId(id);
  if (parsed) return { id, kind: parsed.kind, name: parsed.name };
  return { id, kind: "unknown", name: id };
}

export function findInspectorNode(
  nodes: SubgraphNode[] | undefined,
  entity: { kind: string; name: string; id?: string } | null | undefined,
  selectedId?: string,
): SubgraphNode | undefined {
  if (!nodes?.length) return undefined;
  if (entity?.id) {
    const byId = nodes.find((n) => n.id === entity.id);
    if (byId) return byId;
  }
  if (entity?.name) {
    const upper = entity.name.toUpperCase();
    const byName = nodes.find(
      (n) => n.name.toUpperCase() === upper && (!entity.kind || n.kind === entity.kind),
    );
    if (byName) return byName;
  }
  if (selectedId) return nodes.find((n) => n.id === selectedId);
  return nodes.find((n) => n.is_center);
}

export function edgesForNode(
  nodeId: string | undefined,
  edges:
    | {
        from: string;
        to: string;
        rel_type: string;
        label: string;
        source_file?: string;
        line?: number | null;
        source_method?: string;
        provenance?: string;
        user_asserted?: boolean;
      }[]
    | undefined,
) {
  if (!nodeId || !edges) return { outbound: [], inbound: [] };
  return {
    outbound: edges.filter((e) => e.from === nodeId),
    inbound: edges.filter((e) => e.to === nodeId),
  };
}

export function edgesToReferences(
  edgeList: {
    from: string;
    to: string;
    rel_type: string;
    label: string;
    source_file?: string;
    line?: number | null;
    source_method?: string;
    provenance?: string;
  }[],
  nodes: SubgraphNode[] | undefined,
  direction: "outbound" | "inbound",
): ReferenceItem[] {
  return edgeList.map((e) => {
    const endpointId = direction === "outbound" ? e.to : e.from;
    const ref = resolveEntityRef(endpointId, nodes);
    return {
      id: ref.id,
      name: ref.name,
      kind: ref.kind,
      rel_type: e.rel_type,
      provenance: e.provenance,
      source_file: e.source_file,
      line: e.line,
      source_method: e.source_method,
    };
  });
}

export function localBusinessSummary(
  kind: string,
  name: string,
  outbound: ReferenceItem[],
  inbound: ReferenceItem[],
): string {
  const copybooks = outbound.filter((o) => o.kind === "copybook").length;
  const tables = outbound.filter((o) => o.kind === "table" || o.kind === "sql_include").length;
  const programs = outbound.filter((o) => o.kind === "program" || o.kind === "called_program").length;
  const jobs = outbound.filter((o) => o.kind?.startsWith("jcl_")).length;

  const parts: string[] = [];
  if (kind === "program" || kind === "called_program") {
    parts.push(`${name} is a COBOL program in the estate.`);
    if (copybooks > 0) parts.push(`It references ${copybooks} copybook${copybooks === 1 ? "" : "s"} for shared data layouts.`);
    if (tables > 0) parts.push(`It accesses ${tables} database object${tables === 1 ? "" : "s"}.`);
    if (programs > 0) parts.push(`It calls ${programs} other program${programs === 1 ? "" : "s"}.`);
    if (inbound.length > 0) {
      parts.push(`${inbound.length} artifact${inbound.length === 1 ? "" : "s"} depend on it in the current view.`);
    } else {
      parts.push("Nothing in the current view depends on it directly.");
    }
    return parts.join(" ");
  }
  if (kind === "copybook") {
    return `${name} is a COBOL copybook${inbound.length ? ` used by ${inbound.length} artifact(s) in this view` : ""}.`;
  }
  if (kind.startsWith("jcl_")) {
    if (jobs || programs) parts.push(`${name} orchestrates batch steps in the estate.`);
    else parts.push(`${name} is a JCL artifact in the dependency graph.`);
    return parts.join(" ");
  }
  return `${name} is a ${kind.replace(/_/g, " ")} artifact with ${outbound.length} outbound and ${inbound.length} inbound connection${outbound.length + inbound.length === 1 ? "" : "s"} in this view.`;
}

export function healthLabel(health: string | undefined): string {
  switch (health) {
    case "critical":
      return "High exposure";
    case "warning":
      return "Moderate exposure";
    default:
      return "Low exposure";
  }
}
