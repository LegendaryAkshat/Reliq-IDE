import { create } from "zustand";
import { applyTheme, normalizeTheme, type AppTheme } from "@/lib/theme";

const SETTINGS_KEY = "legacy-studio-settings";

export interface AppSettings {
  autoBuildEstate: boolean;
  theme: AppTheme;
}

const defaults: AppSettings = {
  autoBuildEstate: true,
  theme: "graphite-dark",
};

function loadSettings(): AppSettings {
  try {
    const raw = localStorage.getItem(SETTINGS_KEY);
    if (!raw) return defaults;
    const parsed = JSON.parse(raw) as Partial<AppSettings>;
    return {
      autoBuildEstate: parsed.autoBuildEstate ?? defaults.autoBuildEstate,
      theme: normalizeTheme(parsed.theme),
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
}

export const useSettingsStore = create<SettingsState>((set, get) => ({
  ...loadSettings(),
  setAutoBuildEstate: (v) => {
    const next = { ...get(), autoBuildEstate: v };
    saveSettings({ autoBuildEstate: next.autoBuildEstate, theme: next.theme });
    set({ autoBuildEstate: v });
  },
  setTheme: (v) => {
    applyTheme(v);
    const next = { ...get(), theme: v };
    saveSettings({ autoBuildEstate: next.autoBuildEstate, theme: next.theme });
    set({ theme: v });
  },
}));

export { loadSettings };
