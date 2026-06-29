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
  if (!isTauri()) return;
  try {
    const { Command } = await import("@tauri-apps/plugin-shell");
    const repoRoot = await getRepoRoot();
    Command.create("python-backend", [], {
      cwd: repoRoot,
    }).spawn();
  } catch {
    // Sidecar not configured — user runs npm run dev:api manually
  }
}

async function getRepoRoot(): Promise<string> {
  if (isTauri()) {
    try {
      const { invoke } = await import("@tauri-apps/api/core");
      return (await invoke("get_repo_root")) as string;
    } catch {
      return "..";
    }
  }
  return "..";
}
