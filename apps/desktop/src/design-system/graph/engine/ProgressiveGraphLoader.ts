import type { GraphPayload } from "../utils/graphTransform";

/**
 * Phase 2 — Progressive graph loading.
 * Fetches initial subgraph then expands nodes on demand.
 */
export class ProgressiveGraphLoader {
  private merged: GraphPayload = { nodes: [], edges: [] };

  mergeChunk(chunk: GraphPayload): GraphPayload {
    const nodeIds = new Set(this.merged.nodes.map((n) => n.id));
    for (const n of chunk.nodes) {
      if (!nodeIds.has(n.id)) {
        this.merged.nodes.push(n);
        nodeIds.add(n.id);
      }
    }
    const edgeKeys = new Set(this.merged.edges.map((e) => `${e.from}|${e.to}|${e.rel_type}`));
    for (const e of chunk.edges) {
      const key = `${e.from}|${e.to}|${e.rel_type}`;
      if (!edgeKeys.has(key)) {
        this.merged.edges.push(e);
        edgeKeys.add(key);
      }
    }
    return { ...this.merged, center: chunk.center ?? this.merged.center };
  }

  reset(payload: GraphPayload) {
    this.merged = payload;
  }

  getPayload(): GraphPayload {
    return this.merged;
  }
}

export const progressiveGraphLoader = new ProgressiveGraphLoader();
