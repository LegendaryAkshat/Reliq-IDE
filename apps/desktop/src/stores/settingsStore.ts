import { create } from "zustand";
import { applyTheme, normalizeTheme, type AppTheme } from "@/lib/theme";

const SETTINGS_KEY = "legacy-studio-settings";

export type GraphViewMode = "guide" | "expert";
export type DependencyCenterTab = "brief" | "map";

export interface AppSettings {
  autoBuildEstate: boolean;
  theme: AppTheme;
  graphViewMode: GraphViewMode;
  dependencyCenterTab: DependencyCenterTab;
  demoMode: boolean;
}

const defaults: AppSettings = {
  autoBuildEstate: true,
  theme: "graphite-dark",
  graphViewMode: "guide",
  dependencyCenterTab: "brief",
  demoMode: false,
};

function loadSettings(): AppSettings {
  try {
    const raw = localStorage.getItem(SETTINGS_KEY);
    if (!raw) return defaults;
    const parsed = JSON.parse(raw) as Partial<AppSettings>;
    return {
      autoBuildEstate: parsed.autoBuildEstate ?? defaults.autoBuildEstate,
      theme: normalizeTheme(parsed.theme),
      graphViewMode: parsed.graphViewMode === "expert" ? "expert" : "guide",
      dependencyCenterTab: parsed.dependencyCenterTab === "map" ? "map" : "brief",
      demoMode: parsed.demoMode ?? defaults.demoMode,
    };
  } catch {
    return defaults;
  }
}

function saveSettings(settings: AppSettings) {
  try {
    localStorage.setItem(SETTINGS_KEY, JSON.stringify(settings));
  } catch {
    /* ignore */
  }
}

interface SettingsState extends AppSettings {
  setAutoBuildEstate: (v: boolean) => void;
  setTheme: (v: AppTheme) => void;
  setGraphViewMode: (v: GraphViewMode) => void;
  setDependencyCenterTab: (v: DependencyCenterTab) => void;
  setDemoMode: (v: boolean) => void;
}

function persistSettings(state: AppSettings) {
  saveSettings({
    autoBuildEstate: state.autoBuildEstate,
    theme: state.theme,
    graphViewMode: state.graphViewMode,
    dependencyCenterTab: state.dependencyCenterTab,
    demoMode: state.demoMode,
  });
}

export const useSettingsStore = create<SettingsState>((set, get) => ({
  ...loadSettings(),
  setAutoBuildEstate: (v) => {
    const next = { ...get(), autoBuildEstate: v };
    persistSettings(next);
    set({ autoBuildEstate: v });
  },
  setTheme: (v) => {
    applyTheme(v);
    const next = { ...get(), theme: v };
    persistSettings(next);
    set({ theme: v });
  },
  setGraphViewMode: (v) => {
    const next = { ...get(), graphViewMode: v };
    persistSettings(next);
    set({ graphViewMode: v });
  },
  setDependencyCenterTab: (v) => {
    const next = { ...get(), dependencyCenterTab: v };
    persistSettings(next);
    set({ dependencyCenterTab: v });
  },
  setDemoMode: (v) => {
    const next = { ...get(), demoMode: v };
    persistSettings(next);
    set({ demoMode: v });
  },
}));

export { loadSettings };
