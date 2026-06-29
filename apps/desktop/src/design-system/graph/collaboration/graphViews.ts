import type { Viewport } from "@xyflow/react";

import type { DepthPreset, LayoutKind } from "@/stores/graphStore";

export interface SavedGraphView {
  id: string;
  name: string;
  centerKind: string;
  centerName: string;
  depth: DepthPreset;
  layout: LayoutKind;
  viewport: Viewport;
  createdAt: string;
}

export interface GraphBookmark {
  id: string;
  nodeId: string;
  nodeName: string;
  kind: string;
  note?: string;
}

const VIEWS_KEY = "legacy-studio-graph-views";
const BOOKMARKS_KEY = "legacy-studio-graph-bookmarks";

export function loadSavedViews(projectId: string): SavedGraphView[] {
  try {
    const raw = localStorage.getItem(`${VIEWS_KEY}:${projectId}`);
    return raw ? (JSON.parse(raw) as SavedGraphView[]) : [];
  } catch {
    return [];
  }
}

export function saveGraphView(projectId: string, view: SavedGraphView) {
  const views = loadSavedViews(projectId).filter((v) => v.id !== view.id);
  views.push(view);
  localStorage.setItem(`${VIEWS_KEY}:${projectId}`, JSON.stringify(views));
}

export function loadBookmarks(projectId: string): GraphBookmark[] {
  try {
    const raw = localStorage.getItem(`${BOOKMARKS_KEY}:${projectId}`);
    return raw ? (JSON.parse(raw) as GraphBookmark[]) : [];
  } catch {
    return [];
  }
}

export function addBookmark(projectId: string, bookmark: GraphBookmark) {
  const items = loadBookmarks(projectId).filter((b) => b.id !== bookmark.id);
  items.push(bookmark);
  localStorage.setItem(`${BOOKMARKS_KEY}:${projectId}`, JSON.stringify(items));
}

export function buildShareUrl(params: {
  projectId: string;
  centerKind: string;
  centerName: string;
  depth: number;
  layout: string;
}): string {
  const url = new URL(window.location.href);
  url.searchParams.set("workspace", "dependency");
  url.searchParams.set("project", params.projectId);
  url.searchParams.set("center_kind", params.centerKind);
  url.searchParams.set("center", params.centerName);
  url.searchParams.set("depth", String(params.depth));
  url.searchParams.set("layout", params.layout);
  return url.toString();
}

export type GraphOverlayMode = "none" | "timeline" | "heatmap" | "critical-path" | "execution-replay";
