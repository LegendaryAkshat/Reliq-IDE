import { useWorkspaceStore } from "@/stores/workspaceStore";
import { WorkspaceDashboard } from "@/application/WorkspaceDashboard";
import { EditorWorkspace } from "./EditorWorkspace";
import { DependencyExplorerWorkspace } from "./DependencyExplorer";
import { ProgramExplorerWorkspace } from "./ProgramExplorer";
import { JobExplorerWorkspace } from "./JobExplorer";
import { TerminalWorkspace } from "./TerminalWorkspace";
import { DatasetExplorerWorkspace } from "./DatasetExplorer";
import { SpoolViewerWorkspace } from "./SpoolViewer";
import { InvestigationWorkspace } from "./InvestigationWorkspace";
import { SearchWorkspace } from "./SearchWorkspace";
import { EntryPointsWorkspace } from "./EntryPointsWorkspace";
import { KnowledgeBaseWorkspace } from "./KnowledgeBaseWorkspace";
import { ConnectionManagerWorkspace } from "./ConnectionManager";
import { SettingsWorkspace } from "./SettingsWorkspace";
import { DiagnosticsWorkspace } from "./DiagnosticsWorkspace";
import { ExecutionMemoryWorkspace } from "./ExecutionMemoryWorkspace";
import { ImpactWorkspace } from "./ImpactWorkspace";

export function ActiveWorkspace() {
  const ws = useWorkspaceStore((s) => s.activeWorkspace);

  switch (ws) {
    case "dashboard":
      return <WorkspaceDashboard />;
    case "editor":
      return <EditorWorkspace />;
    case "dependency":
      return <DependencyExplorerWorkspace />;
    case "program":
      return <ProgramExplorerWorkspace />;
    case "jobs":
      return <JobExplorerWorkspace />;
    case "terminal":
      return <TerminalWorkspace />;
    case "dataset":
      return <DatasetExplorerWorkspace />;
    case "spool":
      return <SpoolViewerWorkspace />;
    case "investigation":
      return <InvestigationWorkspace />;
    case "search":
      return <SearchWorkspace />;
    case "compile":
      // Hidden: mock submit eroded trust — redirect until live JES exists
      return <WorkspaceDashboard />;
    case "connection":
      return <ConnectionManagerWorkspace />;
    case "settings":
      return <SettingsWorkspace />;
    case "diagnostics":
      return <DiagnosticsWorkspace />;
    case "entrypoints":
      return <EntryPointsWorkspace />;
    case "impact":
      return <ImpactWorkspace />;
    case "knowledge":
      return <KnowledgeBaseWorkspace />;
    case "execution-memory":
      return <ExecutionMemoryWorkspace />;
    default:
      return <EditorWorkspace />;
  }
}
