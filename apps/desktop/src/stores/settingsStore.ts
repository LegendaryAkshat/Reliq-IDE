import { create } from "zustand";

const SETTINGS_KEY = "legacy-studio-settings";

export interface AppSettings {
  autoBuildEstate: boolean;
  theme: "graphite-dark";
}

const defaults: AppSettings = {
  autoBuildEstate: true,
  theme: "graphite-dark",
};

function loadSettings(): AppSettings {
  try {
    const raw = localStorage.getItem(SETTINGS_KEY);
    return raw ? { ...defaults, ...(JSON.parse(raw) as Partial<AppSettings>) } : defaults;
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
  setTheme: (v: AppSettings["theme"]) => void;
}

export const useSettingsStore = create<SettingsState>((set, get) => ({
  ...loadSettings(),
  setAutoBuildEstate: (v) => {
    const next = { ...get(), autoBuildEstate: v };
    saveSettings({ autoBuildEstate: next.autoBuildEstate, theme: next.theme });
    set({ autoBuildEstate: v });
  },
  setTheme: (v) => {
    const next = { ...get(), theme: v };
    saveSettings({ autoBuildEstate: next.autoBuildEstate, theme: next.theme });
    set({ theme: v });
  },
}));
