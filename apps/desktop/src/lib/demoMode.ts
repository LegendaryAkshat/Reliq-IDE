import { useSettingsStore } from "@/stores/settingsStore";
import { useWorkspaceStore } from "@/stores/workspaceStore";

export const DEMO_ENTRY_PROGRAM = "CBACT01C";
const CARD_DEMO_PATH_FRAGMENT = "aws-mainframe-modernization-carddemo";

/** Optional guided tour on CardDemo open (does not hide navigation). */
export function isGuidedTourEnabled(): boolean {
  if (import.meta.env.VITE_RELIQ_DEMO === "1") return true;
  if (import.meta.env.VITE_RELIQ_DEMO === "0") return false;
  return useSettingsStore.getState().demoMode;
}

export function isCardDemoProject(): boolean {
  const root = useWorkspaceStore.getState().rootPath;
  if (!root) return false;
  return root.toLowerCase().includes(CARD_DEMO_PATH_FRAGMENT);
}

/** Open Dependency Explorer Brief on the CardDemo hero program. */
export function startDemoSession(entryName = DEMO_ENTRY_PROGRAM): void {
  const ws = useWorkspaceStore.getState();
  ws.setGraphCenter({ kind: "program", name: entryName });
  ws.setSelectedEntity({ kind: "program", name: entryName });
  useSettingsStore.getState().setDependencyCenterTab("brief");
  ws.setActiveWorkspace("dependency");
}

/** Guided tour entry — same as demo session; investigation prefill for demo script finale. */
export function startGuidedTour(): void {
  startDemoSession();
  useWorkspaceStore.getState().setInvestigationPrefill(
    "What happens if I change CUSTOMER-RECORD?",
  );
}
