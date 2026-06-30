import { isDarkTheme, type AppTheme } from "@/lib/theme";

export function readCssVar(name: string, fallback = ""): string {
  if (typeof document === "undefined") return fallback;
  const value = getComputedStyle(document.documentElement).getPropertyValue(name).trim();
  return value || fallback;
}

export function getGraphExportBackground(): string {
  return readCssVar("--graph-bg", "#0d0c0c");
}

export function getGraphMinimapMask(): string {
  return readCssVar("--graph-minimap-mask", "rgba(7,8,12,0.75)");
}

export function getGraphDotColor(): string {
  return readCssVar("--graph-dot-color", "rgba(161,161,170,0.12)");
}

export function isGraphLightTheme(theme?: AppTheme): boolean {
  if (theme) return !isDarkTheme(theme);
  if (typeof document === "undefined") return false;
  return document.documentElement.dataset.theme === "graphite-light";
}

export function nodeBgOpacityClass(theme?: AppTheme): string {
  return isGraphLightTheme(theme) ? "/14" : "/8";
}
