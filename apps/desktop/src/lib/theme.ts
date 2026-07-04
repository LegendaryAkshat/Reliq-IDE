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
    description: "Deep obsidian surfaces with indigo + cyan accents — the premium IDE look.",
    swatches: ["#060608", "#101014", "#1c1c24", "#818cf8"],
  },
  {
    id: "graphite-light",
    label: "Graphite Light",
    description: "Crisp light workspaces with indigo + cyan accents matching the premium dark theme.",
    swatches: ["#f5f5f5", "#ffffff", "#ececec", "#6366f1"],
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
