export type AppTheme = "graphite-dark" | "graphite-light";

export interface ThemeOption {
  id: AppTheme;
  label: string;
  description: string;
  swatches: [string, string, string, string];
}

export const THEME_OPTIONS: ThemeOption[] = [
  {
    id: "graphite-dark",
    label: "Graphite Dark",
    description: "Warm graphite surfaces with sky-blue accents — the default IDE look.",
    swatches: ["#0d0c0c", "#161514", "#222120", "#0ea5e9"],
  },
  {
    id: "graphite-light",
    label: "Graphite Light",
    description: "VS Code Light+ inspired — crisp off-white workspaces and deep readable text.",
    swatches: ["#f5f5f5", "#ffffff", "#ececec", "#0078d4"],
  },
];

const VALID_THEMES = new Set<string>(THEME_OPTIONS.map((t) => t.id));

export function normalizeTheme(value: unknown): AppTheme {
  return typeof value === "string" && VALID_THEMES.has(value) ? (value as AppTheme) : "graphite-dark";
}

export function isDarkTheme(theme: AppTheme): boolean {
  return theme === "graphite-dark";
}

export function applyTheme(theme: AppTheme): void {
  const root = document.documentElement;
  root.dataset.theme = theme;
  root.classList.remove("dark", "light");
  root.classList.add(isDarkTheme(theme) ? "dark" : "light");
  root.style.colorScheme = isDarkTheme(theme) ? "dark" : "light";
}

export function getMonacoTheme(theme: AppTheme): "vs-dark" | "vs" {
  return isDarkTheme(theme) ? "vs-dark" : "vs";
}
