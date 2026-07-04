import { create } from "zustand";

import type { Edge, Node, Viewport } from "@xyflow/react";

import { loadSettings, useSettingsStore, type GraphViewMode } from "@/stores/settingsStore";

export type LayoutKind = "swimlane" | "vertical" | "horizontal" | "radial" | "force";

export type DepthPreset = 1 | 2 | 3 | 4 | 0;

export interface GraphViewSnapshot {
  viewport: Viewport;
  layoutKind: LayoutKind;
  selectedNodeIds: string[];
  focusMode: boolean;
}

interface ExpertViewSnapshot {
  depthPreset: DepthPreset;
  layoutKind: LayoutKind;
}

interface GraphState {
  viewMode: GraphViewMode;
  layoutKind: LayoutKind;
  depthPreset: DepthPreset;
  fullscreen: boolean;
  showLegend: boolean;
  showMinimap: boolean;
  spacePanActive: boolean;
  focusMode: boolean;
  selectedNodeIds: string[];
  highlightedNodeIds: Set<string>;
  highlightedEdgeIds: Set<string>;
  fadedNodeIds: Set<string>;
  flashNodeId: string | null;
  collapsedNodeIds: Set<string>;
  searchQuery: string;
  viewport: Viewport;
  history: GraphViewSnapshot[];
  historyIndex: number;
  layoutAnimating: boolean;
  pinnedNodeIds: Set<string>;
  swimlaneUserOverride: boolean;
  expertViewSnapshot: ExpertViewSnapshot | null;

  setViewMode: (mode: GraphViewMode) => void;
  setLayoutKind: (kind: LayoutKind) => void;
  setDepthPreset: (depth: DepthPreset) => void;
  setFullscreen: (v: boolean) => void;
  toggleLegend: () => void;
  toggleMinimap: () => void;
  setSpacePanActive: (v: boolean) => void;
  setFocusMode: (v: boolean) => void;
  setSelectedNodeIds: (ids: string[]) => void;
  addSelectedNodeId: (id: string) => void;
  clearSelection: () => void;
  setHighlight: (nodes: Set<string>, edges: Set<string>, faded: Set<string>) => void;
  clearHighlight: () => void;
  setFlashNodeId: (id: string | null) => void;
  toggleCollapsed: (id: string) => void;
  setSearchQuery: (q: string) => void;
  setViewport: (vp: Viewport) => void;
  setLayoutAnimating: (v: boolean) => void;
  pushHistory: (snapshot: GraphViewSnapshot) => void;
  undo: () => GraphViewSnapshot | null;
  redo: () => GraphViewSnapshot | null;
  resetView: () => void;
  pinNode: (id: string) => void;
  clearPinnedNodes: () => void;
  relayoutTick: number;
  requestRelayout: () => void;
}

const defaultViewport: Viewport = { x: 0, y: 0, zoom: 1 };
const initialViewMode = loadSettings().graphViewMode;

export const useGraphStore = create<GraphState>((set, get) => ({
  viewMode: initialViewMode,
  layoutKind: initialViewMode === "guide" ? "vertical" : "swimlane",
  depthPreset: initialViewMode === "guide" ? 1 : 2,
  fullscreen: false,
  showLegend: true,
  showMinimap: true,
  spacePanActive: false,
  focusMode: false,
  selectedNodeIds: [],
  highlightedNodeIds: new Set(),
  highlightedEdgeIds: new Set(),
  fadedNodeIds: new Set(),
  flashNodeId: null,
  collapsedNodeIds: new Set(),
  searchQuery: "",
  viewport: defaultViewport,
  history: [],
  historyIndex: -1,
  layoutAnimating: false,
  pinnedNodeIds: new Set<string>(),
  relayoutTick: 0,
  swimlaneUserOverride: false,
  expertViewSnapshot: null,

  setViewMode: (mode) => {
    const state = get();
    if (mode === "guide") {
      set({
        viewMode: mode,
        expertViewSnapshot: { depthPreset: state.depthPreset, layoutKind: state.layoutKind },
        depthPreset: 1,
        layoutKind: "vertical",
        swimlaneUserOverride: false,
      });
    } else {
      const snap = state.expertViewSnapshot;
      set({
        viewMode: mode,
        depthPreset: snap?.depthPreset ?? 2,
        layoutKind: snap?.layoutKind ?? "swimlane",
      });
    }
    useSettingsStore.getState().setGraphViewMode(mode);
  },
  setLayoutKind: (kind) =>
    set({
      layoutKind: kind,
      swimlaneUserOverride: kind === "swimlane",
    }),
  setDepthPreset: (depth) => set({ depthPreset: depth }),
  setFullscreen: (v) => set({ fullscreen: v }),
  toggleLegend: () => set((s) => ({ showLegend: !s.showLegend })),
  toggleMinimap: () => set((s) => ({ showMinimap: !s.showMinimap })),
  setSpacePanActive: (v) => set({ spacePanActive: v }),
  setFocusMode: (v) => set({ focusMode: v }),
  setSelectedNodeIds: (ids) => set({ selectedNodeIds: ids }),
  addSelectedNodeId: (id) =>
    set((s) => ({
      selectedNodeIds: s.selectedNodeIds.includes(id) ? s.selectedNodeIds : [...s.selectedNodeIds, id],
    })),
  clearSelection: () => set({ selectedNodeIds: [], focusMode: false }),
  setHighlight: (nodes, edges, faded) =>
    set({ highlightedNodeIds: nodes, highlightedEdgeIds: edges, fadedNodeIds: faded, focusMode: true }),
  clearHighlight: () =>
    set({
      highlightedNodeIds: new Set(),
      highlightedEdgeIds: new Set(),
      fadedNodeIds: new Set(),
      focusMode: false,
    }),
  setFlashNodeId: (id) => set({ flashNodeId: id }),
  toggleCollapsed: (id) =>
    set((s) => {
      const next = new Set(s.collapsedNodeIds);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return { collapsedNodeIds: next };
    }),
  setSearchQuery: (q) => set({ searchQuery: q }),
  setViewport: (vp) => set({ viewport: vp }),
  setLayoutAnimating: (v) => set({ layoutAnimating: v }),
  pushHistory: (snapshot) =>
    set((s) => {
      const trimmed = s.history.slice(0, s.historyIndex + 1);
      return { history: [...trimmed, snapshot], historyIndex: trimmed.length };
    }),
  undo: () => {
    const { history, historyIndex } = get();
    if (historyIndex <= 0) return null;
    const next = historyIndex - 1;
    set({ historyIndex: next });
    return history[next] ?? null;
  },
  redo: () => {
    const { history, historyIndex } = get();
    if (historyIndex >= history.length - 1) return null;
    const next = historyIndex + 1;
    set({ historyIndex: next });
    return history[next] ?? null;
  },
  resetView: () =>
    set({
      viewport: defaultViewport,
      selectedNodeIds: [],
      focusMode: false,
      highlightedNodeIds: new Set(),
      highlightedEdgeIds: new Set(),
      fadedNodeIds: new Set(),
      pinnedNodeIds: new Set(),
    }),
  pinNode: (id) =>
    set((s) => {
      const next = new Set(s.pinnedNodeIds);
      next.add(id);
      return { pinnedNodeIds: next };
    }),
  clearPinnedNodes: () => set({ pinnedNodeIds: new Set(), relayoutTick: get().relayoutTick + 1 }),
  requestRelayout: () => set({ relayoutTick: get().relayoutTick + 1 }),
}));

export type { Node, Edge, GraphViewMode };
