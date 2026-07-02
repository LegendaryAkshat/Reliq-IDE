import { useWorkspaceStore } from "@/stores/workspaceStore";
import { ActiveWorkspace } from "@/workspaces";
import { ActivityBar } from "./ActivityBar";
import { StatusBar } from "@/components/StatusBar";
import { CommandPalette } from "@/components/CommandPalette";
import { useEstateBuildPoll } from "@/lib/useEstateBuildPoll";
import { useProjectRagEnsure } from "@/lib/useProjectRagEnsure";

export function AppShell() {
  const projectId = useWorkspaceStore((s) => s.projectId);
  useEstateBuildPoll(projectId);
  useProjectRagEnsure(projectId);

  if (!projectId) return null;
  return (
    <div className="flex h-full flex-col">
      <CommandPalette />
      <div className="flex min-h-0 flex-1">
        <ActivityBar />
        <div className="flex min-h-0 flex-1 flex-col">
          <ActiveWorkspace />
        </div>
      </div>
      <StatusBar />
    </div>
  );
}
