/** Native folder picker + Tauri detection */

export function isTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export async function pickFolder(): Promise<string | null> {
  if (isTauri()) {
    try {
      const { open } = await import("@tauri-apps/plugin-dialog");
      const selected = await open({ directory: true, multiple: false, title: "Open codebase folder" });
      if (typeof selected === "string") return selected;
      return null;
    } catch {
      return null;
    }
  }
  return null;
}

export async function startBackendSidecar(): Promise<void> {
  // Pure Rust/Tauri backend — no Python sidecar required.
}
