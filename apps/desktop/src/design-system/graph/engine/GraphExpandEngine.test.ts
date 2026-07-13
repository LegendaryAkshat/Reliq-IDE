import { describe, expect, it } from "vitest";

import { GraphExpandEngine } from "./GraphExpandEngine";
import type { GraphPayload } from "../utils/graphTransform";

const focusChunk: GraphPayload = {
  center: { id: "program:A", kind: "program", name: "A", health: "healthy", dependency_count: 2 },
  nodes: [
    { id: "program:A", kind: "program", name: "A", health: "healthy", dependency_count: 2, hidden_neighbor_count: 1 },
    { id: "program:B", kind: "program", name: "B", health: "healthy", dependency_count: 1, hidden_neighbor_count: 0 },
  ],
  edges: [{ from: "program:A", to: "program:B", rel_type: "CALLS", label: "Calls" }],
};

describe("GraphExpandEngine", () => {
  it("seeds visible set from chunk", () => {
    const engine = new GraphExpandEngine();
    engine.applySeed("program:A", "program", "A", focusChunk, "guide");
    const projected = engine.projectPayload();
    expect(projected.nodes.map((n) => n.id).sort()).toEqual(["program:A", "program:B"]);
  });

  it("expand adds nodes to visible and projects edges", () => {
    const engine = new GraphExpandEngine();
    engine.applySeed("program:A", "program", "A", focusChunk, "guide");
    const expandChunk: GraphPayload = {
      nodes: [
        ...focusChunk.nodes,
        { id: "program:C", kind: "program", name: "C", health: "healthy", dependency_count: 0 },
      ],
      edges: [
        ...focusChunk.edges,
        { from: "program:B", to: "program:C", rel_type: "CALLS", label: "Calls" },
      ],
    };
    engine.applyExpand(expandChunk, ["program:C"]);
    const projected = engine.projectPayload();
    expect(projected.nodes.some((n) => n.id === "program:C")).toBe(true);
    expect(projected.edges.some((e) => e.to === "program:C")).toBe(true);
  });

  it("collapse resets visible to focus only", () => {
    const engine = new GraphExpandEngine();
    engine.applySeed("program:A", "program", "A", focusChunk, "guide");
    engine.collapseToSeed();
    const projected = engine.projectPayload();
    expect(projected.nodes.map((n) => n.id)).toEqual(["program:A"]);
  });
});
