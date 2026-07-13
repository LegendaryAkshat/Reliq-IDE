import type { GraphPayload } from "../utils/graphTransform";
import { DEFAULT_EXPAND_BUDGET, type GraphProjection } from "../constants/edgeProjection";

export type ExpandMode = "seed" | "expand" | "global";

export interface ExpandState {
  focusId: string;
  focusKind: string;
  focusName: string;
  visible: Set<string>;
  depth: number;
  mode: GraphProjection;
  budget: number;
}

export class GraphExpandEngine {
  private cache: GraphPayload = { nodes: [], edges: [] };
  private state: ExpandState | null = null;

  getState(): ExpandState | null {
    return this.state;
  }

  getCache(): GraphPayload {
    return this.cache;
  }

  resetCache() {
    this.cache = { nodes: [], edges: [] };
    this.state = null;
  }

  mergeIntoCache(chunk: GraphPayload) {
    const nodeIds = new Set(this.cache.nodes.map((n) => n.id));
    for (const n of chunk.nodes) {
      if (!nodeIds.has(n.id)) {
        this.cache.nodes.push(n);
        nodeIds.add(n.id);
      } else {
        const idx = this.cache.nodes.findIndex((x) => x.id === n.id);
        if (idx >= 0) this.cache.nodes[idx] = { ...this.cache.nodes[idx]!, ...n };
      }
    }
    const edgeKeys = new Set(this.cache.edges.map((e) => `${e.from}|${e.to}|${e.rel_type}`));
    for (const e of chunk.edges) {
      const key = `${e.from}|${e.to}|${e.rel_type}`;
      if (!edgeKeys.has(key)) {
        this.cache.edges.push(e);
        edgeKeys.add(key);
      }
    }
    if (chunk.center) this.cache.center = chunk.center;
  }

  applySeed(
    focusId: string,
    focusKind: string,
    focusName: string,
    chunk: GraphPayload,
    mode: GraphProjection,
    budget = DEFAULT_EXPAND_BUDGET,
  ): ExpandState {
    this.cache = { nodes: [], edges: [] };
    this.mergeIntoCache(chunk);
    const visible = new Set(chunk.nodes.map((n) => n.id));
    if (!visible.has(focusId)) visible.add(focusId);
    this.state = {
      focusId,
      focusKind,
      focusName,
      visible,
      depth: 0,
      mode,
      budget,
    };
    return this.state;
  }

  applyExpand(chunk: GraphPayload, addedIds: string[]): ExpandState {
    if (!this.state) throw new Error("GraphExpandEngine: expand before seed");
    this.mergeIntoCache(chunk);
    for (const id of addedIds) this.state.visible.add(id);
    this.state = { ...this.state, depth: this.state.depth + 1 };
    return this.state;
  }

  collapseToSeed(): ExpandState | null {
    if (!this.state) return null;
    this.state = {
      ...this.state,
      visible: new Set([this.state.focusId]),
      depth: 0,
    };
    return this.state;
  }

  projectPayload(): GraphPayload {
    if (!this.state) return this.cache;
    const visible = this.state.visible;
    const nodes = this.cache.nodes.filter((n) => visible.has(n.id));
    const edges = this.cache.edges.filter((e) => visible.has(e.from) && visible.has(e.to));
    const focusId = this.state.focusId;
    return {
      center: this.cache.center,
      nodes: nodes.map((n) => ({
        ...n,
        is_center: n.id === focusId,
      })),
      edges,
    };
  }

  visibleIds(): string[] {
    return this.state ? [...this.state.visible] : [];
  }

  pinnedVisible(pinned: Set<string>) {
    if (!this.state) return;
    for (const id of pinned) this.state.visible.add(id);
  }

  removeVisible(ids: Iterable<string>) {
    if (!this.state) return;
    for (const id of ids) this.state.visible.delete(id);
    this.state.visible.add(this.state.focusId);
  }
}
