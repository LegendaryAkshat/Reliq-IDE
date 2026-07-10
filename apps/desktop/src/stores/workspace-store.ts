import { create } from "zustand";

import { supportsEditorAnalysis } from "@/lib/editorAnalysis";
import { normalizeFilePath } from "@/lib/normalizeFilePath";
import type { InvestigationMessage } from "@/types/investigationChat";
import {
  clearStoredMainframeConnection,
  loadStoredMainframeConnection,
  saveStoredMainframeConnection,
  type MainframeConnectionConfig,
} from "@/lib/mainframeConnection";

export interface OpenTab {
  path: string;
  name: string;
  ext: string;
  dirty?: boolean;
}

export type WorkspaceId =
  | "editor"
  | "dependency"
  | "program"
  | "jobs"
  | "terminal"
  | "investigation"
  | "dataset"
  | "spool"
  | "compile"
  | "search"
  | "settings"
  | "diagnostics"
  | "connection"
  | "dashboard"
  | "entrypoints"
  | "knowledge"
  | "execution-memory";

export type BackgroundVariant =
  | "editor"
  | "terminal"
  | "investigation"
  | "graph"
  | "jobs"
  | "default";

export interface SelectedEntity {
  kind: string;
  name: string;
  id?: string;
}

export interface RecentWorkspace {
  projectId: string;
  rootPath: string;
  name: string;
  openedAt: string;
}

interface WorkspaceState {
  // Original workspace selection state
  activeWorkspaceId: string | null;
  setActiveWorkspaceId: (workspaceId: string | null) => void;

  // Codebase Explorer states
  projectId: string | null;
  rootPath: string | null;
  backendReady: boolean;
  openTabs: OpenTab[];
  activeTabPath: string | null;
  editorMode: "code" | "analysis" | "preview";
  splitEditor: boolean;
  activeWorkspace: WorkspaceId;
  assistantOpen: boolean;
  commandPaletteOpen: boolean;
  bottomPanelOpen: boolean;
  bottomPanelTab: string;
  selectedEntity: SelectedEntity | null;
  selectedJobId: string | null;
  graphCenter: SelectedEntity | null;
  recentWorkspaces: RecentWorkspace[];
  estateBuilding: boolean;
  estateReady: boolean;
  prefilledSearchQuery: string | null;
  investigationPrefill: string | null;
  investigationMessages: InvestigationMessage[];
  investigationInput: string;
  lastChatSources: { kind: string; label: string; detail: string }[];
  mainframeConnection: MainframeConnectionConfig | null;
  mainframeConnectionConfigured: boolean;
  directMainframeLogin: boolean;
  tabContents: Record<string, string>;
  editorReadOnly: boolean;

  setProject: (id: string, root: string, name?: string) => void;
  clearProject: () => void;
  setBackendReady: (v: boolean) => void;
  openFile: (tab: OpenTab) => void;
  closeTab: (path: string) => void;
  setActiveTab: (path: string | null) => void;
  setEditorMode: (mode: "code" | "analysis" | "preview") => void;
  setSplitEditor: (v: boolean) => void;
  setActiveWorkspace: (ws: WorkspaceId) => void;
  toggleAssistant: () => void;
  setCommandPaletteOpen: (v: boolean) => void;
  setBottomPanelOpen: (v: boolean) => void;
  setBottomPanelTab: (tab: string) => void;
  setSelectedEntity: (e: SelectedEntity | null) => void;
  setSelectedJobId: (id: string | null) => void;
  openSpoolViewer: (jobId: string) => void;
  setGraphCenter: (e: SelectedEntity | null) => void;
  loadRecentWorkspaces: () => void;
  setEstateBuilding: (v: boolean) => void;
  setEstateReady: (v: boolean) => void;
  setPrefilledSearchQuery: (q: string | null) => void;
  setInvestigationPrefill: (q: string | null) => void;
  setInvestigationMessages: (messages: InvestigationMessage[]) => void;
  setInvestigationInput: (input: string) => void;
  clearInvestigationChat: () => void;
  setLastChatSources: (sources: { kind: string; label: string; detail: string }[]) => void;
  setMainframeConnection: (
    config: MainframeConnectionConfig | null,
    options?: { directLogin?: boolean },
  ) => void;
  setMainframeConnectionConfigured: (v: boolean) => void;
  setTabContent: (path: string, content: string) => void;
  markTabDirty: (path: string, dirty: boolean) => void;
  setEditorReadOnly: (v: boolean) => void;
}

const RECENT_KEY = "legacy-studio-recent";

function saveRecent(list: RecentWorkspace[]) {
  try {
    localStorage.setItem(RECENT_KEY, JSON.stringify(list.slice(0, 8)));
  } catch {
    /* ignore */
  }
}

function loadRecent(): RecentWorkspace[] {
  try {
    const raw = localStorage.getItem(RECENT_KEY);
    return raw ? (JSON.parse(raw) as RecentWorkspace[]) : [];
  } catch {
    return [];
  }
}

export const useWorkspaceStore = create<WorkspaceState>((set, get) => ({
  // Original workspace state implementation
  activeWorkspaceId: null,
  setActiveWorkspaceId: (workspaceId) => set({ activeWorkspaceId: workspaceId }),

  // Codebase Explorer states implementation
  projectId: null,
  rootPath: null,
  backendReady: false,
  openTabs: [],
  activeTabPath: null,
  editorMode: "code",
  splitEditor: false,
  activeWorkspace: "editor",
  assistantOpen: true,
  commandPaletteOpen: false,
  bottomPanelOpen: true,
  bottomPanelTab: "references",
  selectedEntity: null,
  selectedJobId: null,
  graphCenter: null,
  recentWorkspaces: loadRecent(),
  estateBuilding: false,
  estateReady: false,
  prefilledSearchQuery: null,
  investigationPrefill: null,
  investigationMessages: [],
  investigationInput: "",
  lastChatSources: [],
  mainframeConnection: loadStoredMainframeConnection(),
  mainframeConnectionConfigured: Boolean(loadStoredMainframeConnection()),
  directMainframeLogin: false,
  tabContents: {},
  editorReadOnly: false,

  setProject: (id, root, name) => {
    const prevId = get().projectId;
    const label = name || root.split(/[/\\]/).pop() || root;
    const entry: RecentWorkspace = {
      projectId: id,
      rootPath: root,
      name: label,
      openedAt: new Date().toISOString(),
    };
    const filtered = [entry, ...get().recentWorkspaces.filter((r) => r.projectId !== id)].slice(0, 8);
    saveRecent(filtered);
    set({
      projectId: id,
      rootPath: root,
      recentWorkspaces: filtered,
      activeWorkspace: "dashboard",
      activeWorkspaceId: id,
      ...(prevId !== id
        ? {
            investigationMessages: [],
            investigationInput: "",
            lastChatSources: [],
          }
        : {}),
    });
  },
  clearProject: () =>
    set({
      projectId: null,
      rootPath: null,
      openTabs: [],
      activeTabPath: null,
      selectedEntity: null,
      selectedJobId: null,
      graphCenter: null,
      activeWorkspaceId: null,
      mainframeConnection: null,
      mainframeConnectionConfigured: false,
      directMainframeLogin: false,
      investigationMessages: [],
      investigationInput: "",
      lastChatSources: [],
    }),
  setBackendReady: (v) => set({ backendReady: v }),
  openFile: (tab) => {
    // #region agent log
    fetch('http://127.0.0.1:7718/ingest/cc43555e-a824-456f-a063-fc02faae2d92',{method:'POST',headers:{'Content-Type':'application/json','X-Debug-Session-Id':'2ded22'},body:JSON.stringify({sessionId:'2ded22',runId:'pre-fix2',hypothesisId:'G',location:'workspace-store.ts:openFile',message:'openFile called',data:{name:tab.name,ext:tab.ext,path:tab.path,centersGraph:supportsEditorAnalysis(tab.ext)},timestamp:Date.now()})}).catch(()=>{});
    // #endregion
    const rootPath = get().rootPath;
    const path = normalizeFilePath(tab.path, rootPath);
    const name = tab.name || path.split(/[/\\]/).pop() || path;
    const ext =
      tab.ext ||
      (name.includes(".") ? name.split(".").pop()!.toLowerCase() : "cbl");
    const normalizedTab = { ...tab, path, name, ext };
    const tabs = get().openTabs;
    if (!tabs.find((t) => t.path === path)) {
      set({ openTabs: [...tabs, normalizedTab], activeTabPath: path, activeWorkspace: "editor" });
    } else {
      set({ activeTabPath: path, activeWorkspace: "editor" });
    }
    if (supportsEditorAnalysis(ext)) {
      const progName = name.replace(/\.[^.]+$/, "").toUpperCase();
      set({
        graphCenter: { kind: "program", name: progName },
        selectedEntity: { kind: "program", name: progName },
      });
    }
  },
  closeTab: (path) => {
    const tabs = get().openTabs.filter((t) => t.path !== path);
    const active = get().activeTabPath;
    set({
      openTabs: tabs,
      activeTabPath: active === path ? tabs[tabs.length - 1]?.path ?? null : active,
    });
  },
  setActiveTab: (path) => set({ activeTabPath: path }),
  setEditorMode: (mode) => set({ editorMode: mode }),
  setSplitEditor: (v) => set({ splitEditor: v }),
  setActiveWorkspace: (ws) => set({ activeWorkspace: ws }),
  toggleAssistant: () => set({ assistantOpen: !get().assistantOpen }),
  setCommandPaletteOpen: (v) => set({ commandPaletteOpen: v }),
  setBottomPanelOpen: (v) => set({ bottomPanelOpen: v }),
  setBottomPanelTab: (tab) => set({ bottomPanelTab: tab, bottomPanelOpen: true }),
  setSelectedEntity: (e) => set({ selectedEntity: e }),
  setSelectedJobId: (id) => set({ selectedJobId: id }),
  openSpoolViewer: (jobId) => set({ selectedJobId: jobId, activeWorkspace: "spool" }),
  setGraphCenter: (e) => set({ graphCenter: e }),
  loadRecentWorkspaces: () => set({ recentWorkspaces: loadRecent() }),
  setEstateBuilding: (v) => set({ estateBuilding: v }),
  setEstateReady: (v) => set({ estateReady: v }),
  setPrefilledSearchQuery: (q) => set({ prefilledSearchQuery: q }),
  setInvestigationPrefill: (q) => set({ investigationPrefill: q }),
  setInvestigationMessages: (messages) => set({ investigationMessages: messages }),
  setInvestigationInput: (input) => set({ investigationInput: input }),
  clearInvestigationChat: () => set({ investigationMessages: [], investigationInput: "", lastChatSources: [] }),
  setLastChatSources: (sources) => set({ lastChatSources: sources }),
  setMainframeConnection: (config, options) => {
    if (config) {
      saveStoredMainframeConnection(config);
    } else {
      clearStoredMainframeConnection();
    }
    set({
      mainframeConnection: config,
      mainframeConnectionConfigured: config != null,
      directMainframeLogin:
        options?.directLogin ?? (config == null ? false : get().directMainframeLogin),
    });
  },
  setMainframeConnectionConfigured: (v) => set({ mainframeConnectionConfigured: v }),
  setTabContent: (path, content) =>
    set({ tabContents: { ...get().tabContents, [path]: content } }),
  markTabDirty: (path, dirty) =>
    set({
      openTabs: get().openTabs.map((t) => (t.path === path ? { ...t, dirty } : t)),
    }),
  setEditorReadOnly: (v) => set({ editorReadOnly: v }),
}));
