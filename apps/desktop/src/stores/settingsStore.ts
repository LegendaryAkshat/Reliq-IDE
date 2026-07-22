import { create } from "zustand";
import { applyTheme, normalizeTheme, type AppTheme } from "@/lib/theme";
import type { LogLevel } from '@reliq/types';
import {
  loadConnectionSettings,
  saveConnectionSettings,
} from "@/api/transport";

const SETTINGS_KEY = "reliq-settings";

export type GraphViewMode = "guide" | "expert" | "io";
export type DependencyCenterTab = "brief" | "map";

export interface AppSettings {
  autoBuildEstate: boolean;
  theme: AppTheme;
  graphViewMode: GraphViewMode;
  dependencyCenterTab: DependencyCenterTab;
  demoMode: boolean;
  logLevel: LogLevel;
  telemetryEnabled: boolean;
  remoteApiUrl: string;
  authToken: string;
  useRemoteApi: boolean;
}

const connection = loadConnectionSettings();

const defaults: AppSettings = {
  autoBuildEstate: true,
  theme: "graphite-dark",
  graphViewMode: "guide",
  dependencyCenterTab: "brief",
  demoMode: false,
  logLevel: "info",
  telemetryEnabled: false,
  remoteApiUrl: connection.remoteApiUrl,
  authToken: connection.authToken,
  useRemoteApi: connection.useRemoteApi,
};

function loadSettings(): AppSettings {
  try {
    const raw = localStorage.getItem(SETTINGS_KEY);
    if (!raw) return defaults;
    const parsed = JSON.parse(raw) as Partial<AppSettings>;
    return {
      autoBuildEstate: parsed.autoBuildEstate ?? defaults.autoBuildEstate,
      theme: normalizeTheme(parsed.theme),
      graphViewMode:
        parsed.graphViewMode === "expert" || parsed.graphViewMode === "io"
          ? parsed.graphViewMode
          : "guide",
      dependencyCenterTab: parsed.dependencyCenterTab === "map" ? "map" : "brief",
      demoMode: parsed.demoMode ?? defaults.demoMode,
      logLevel: parsed.logLevel ?? defaults.logLevel,
      telemetryEnabled: parsed.telemetryEnabled ?? defaults.telemetryEnabled,
      remoteApiUrl: parsed.remoteApiUrl ?? connection.remoteApiUrl,
      authToken: parsed.authToken ?? connection.authToken,
      useRemoteApi: parsed.useRemoteApi ?? connection.useRemoteApi,
    };
  } catch {
    return defaults;
  }
}

function saveSettings(settings: AppSettings) {
  try {
    localStorage.setItem(SETTINGS_KEY, JSON.stringify(settings));
    saveConnectionSettings({
      remoteApiUrl: settings.remoteApiUrl,
      authToken: settings.authToken,
      useRemoteApi: settings.useRemoteApi,
    });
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
  setLogLevel: (v: LogLevel) => void;
  setTelemetryEnabled: (v: boolean) => void;
  setRemoteApiUrl: (v: string) => void;
  setAuthToken: (v: string) => void;
  setUseRemoteApi: (v: boolean) => void;
}

function persistSettings(state: AppSettings) {
  saveSettings({
    autoBuildEstate: state.autoBuildEstate,
    theme: state.theme,
    graphViewMode: state.graphViewMode,
    dependencyCenterTab: state.dependencyCenterTab,
    demoMode: state.demoMode,
    logLevel: state.logLevel,
    telemetryEnabled: state.telemetryEnabled,
    remoteApiUrl: state.remoteApiUrl,
    authToken: state.authToken,
    useRemoteApi: state.useRemoteApi,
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
  setLogLevel: (v) => {
    const next = { ...get(), logLevel: v };
    persistSettings(next);
    set({ logLevel: v });
  },
  setTelemetryEnabled: (v) => {
    const next = { ...get(), telemetryEnabled: v };
    persistSettings(next);
    set({ telemetryEnabled: v });
  },
  setRemoteApiUrl: (v) => {
    const next = { ...get(), remoteApiUrl: v };
    persistSettings(next);
    set({ remoteApiUrl: v });
  },
  setAuthToken: (v) => {
    const next = { ...get(), authToken: v };
    persistSettings(next);
    set({ authToken: v });
  },
  setUseRemoteApi: (v) => {
    const next = { ...get(), useRemoteApi: v };
    persistSettings(next);
    set({ useRemoteApi: v });
  },
}));

export { loadSettings };
