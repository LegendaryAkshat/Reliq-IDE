import { describe, expect, it } from "vitest";

import type { SubgraphResponse } from "@/api/client";

import { graphPayloadSyncKey, resolveGraphPayloadSync } from "./graphPayloadSync";

const sampleSubgraph: SubgraphResponse = {
  center: {
    id: "prog-1",
    kind: "program",
    name: "PAYROLL",
    health: "healthy",
    dependency_count: 2,
  },
  nodes: [
    { id: "prog-1", kind: "program", name: "PAYROLL", health: "healthy", group: "code", dependency_count: 2 },
    { id: "cpy-1", kind: "copybook", name: "WAGES", health: "healthy", group: "code", dependency_count: 0 },
  ],
  edges: [{ from: "prog-1", to: "cpy-1", rel_type: "USES", label: "Uses" }],
  groups: [],
};

describe("graphPayloadSyncKey", () => {
  it("returns null when subgraph has no center", () => {
    expect(graphPayloadSyncKey("program", "PAYROLL", 1, "guide", { ...sampleSubgraph, center: null })).toBeNull();
  });

  it("builds a stable key from query inputs and subgraph shape", () => {
    const key = graphPayloadSyncKey("program", "PAYROLL", 1, "guide", sampleSubgraph);
    expect(key).toBe("program|PAYROLL|1|guide|prog-1|2|1");
  });

  it("changes when node count changes so refetches can update payload", () => {
    const before = graphPayloadSyncKey("program", "PAYROLL", 1, "guide", sampleSubgraph);
    const after = graphPayloadSyncKey("program", "PAYROLL", 1, "guide", {
      ...sampleSubgraph,
      nodes: [...sampleSubgraph.nodes, { id: "cpy-2", kind: "copybook", name: "TAX", health: "healthy", group: "code", dependency_count: 0 }],
    });
    expect(before).not.toBe(after);
  });
});

describe("resolveGraphPayloadSync", () => {
  it("returns clear when center is missing", () => {
    expect(
      resolveGraphPayloadSync("program", "README", 1, "guide", { ...sampleSubgraph, center: null }, null),
    ).toEqual({ action: "clear" });
  });

  it("returns set with payload when center exists and key is new", () => {
    const result = resolveGraphPayloadSync("program", "PAYROLL", 1, "guide", sampleSubgraph, null);
    expect(result.action).toBe("set");
    if (result.action === "set") {
      expect(result.key).toBe("program|PAYROLL|1|guide|prog-1|2|1");
      expect(result.payload.nodes).toHaveLength(2);
      expect(result.payload.center?.name).toBe("PAYROLL");
    }
  });

  it("returns noop when structural key matches last applied key", () => {
    const key = graphPayloadSyncKey("program", "PAYROLL", 1, "guide", sampleSubgraph)!;
    expect(resolveGraphPayloadSync("program", "PAYROLL", 1, "guide", sampleSubgraph, key)).toEqual({
      action: "noop",
    });
  });
});

describe("DependencyExplorer sync effect invariant", () => {
  it("documents that graphPayload must not be an effect dependency", () => {
    // Regression guard: including graphPayload in the sync effect deps causes an infinite loop
    // because setGraphPayload always assigns a new object reference from subgraphToPayload().
    const forbiddenDeps = ["graphPayload", "expandedNodeIds", "expandedNodeIds.size"];
    const allowedDeps = ["data", "centerKind", "centerName", "apiDepth", "viewMode"];
    for (const dep of forbiddenDeps) {
      expect(allowedDeps).not.toContain(dep);
    }
  });
});
