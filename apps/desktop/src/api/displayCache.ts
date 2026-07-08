import { invoke } from "@tauri-apps/api/core";
import { isTauri } from "@/lib/tauri";

export async function cacheDisplaySnapshot(
  projectId: string,
  cacheKey: string,
  payload: unknown,
): Promise<void> {
  if (!isTauri()) return;
  try {
    await invoke("display_cache_put", {
      projectId,
      cacheKey,
      payload,
    });
  } catch {
    /* best-effort offline cache */
  }
}

export async function readDisplaySnapshot<T>(
  projectId: string,
  cacheKey: string,
): Promise<T | null> {
  if (!isTauri()) return null;
  try {
    return await invoke<T>("display_cache_get", { projectId, cacheKey });
  } catch {
    return null;
  }
}

export async function listDisplaySnapshots(projectId: string) {
  if (!isTauri()) return [];
  try {
    return await invoke<
      { project_id: string; cache_key: string; updated_at: string; byte_size: number }[]
    >("display_cache_list", { projectId });
  } catch {
    return [];
  }
}

export async function clearDisplayCache(projectId: string): Promise<void> {
  if (!isTauri()) return;
  try {
    await invoke("display_cache_clear_project", { projectId });
  } catch {
    /* ignore */
  }
}

/** Derive a stable cache key from an API path (without query ordering issues). */
export function displayCacheKey(path: string): string {
  const noLeading = path.startsWith("/") ? path.slice(1) : path;
  return noLeading.replace(/\//g, ":");
}
