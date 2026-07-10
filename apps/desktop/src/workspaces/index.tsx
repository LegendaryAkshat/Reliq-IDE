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
import { CompileWizardWorkspace } from "./CompileWizard";
import { EntryPointsWorkspace } from "./EntryPointsWorkspace";
import { KnowledgeBaseWorkspace } from "./KnowledgeBaseWorkspace";
import { ConnectionManagerWorkspace } from "./ConnectionManager";
import { SettingsWorkspace } from "./SettingsWorkspace";
import { DiagnosticsWorkspace } from "./DiagnosticsWorkspace";
import { ExecutionMemoryWorkspace } from "./ExecutionMemoryWorkspace";

export function ActiveWorkspace() {
  const ws = useWorkspaceStore((s) => s.activeWorkspace);
  // #region agent log
  fetch('http://127.0.0.1:7718/ingest/cc43555e-a824-456f-a063-fc02faae2d92',{method:'POST',headers:{'Content-Type':'application/json','X-Debug-Session-Id':'2ded22'},body:JSON.stringify({sessionId:'2ded22',runId:'pre-fix2',hypothesisId:'G',location:'workspaces/index.tsx:ActiveWorkspace',message:'ActiveWorkspace render',data:{ws},timestamp:Date.now()})}).catch(()=>{});
  // #endregion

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
      return <CompileWizardWorkspace />;
    case "connection":
      return <ConnectionManagerWorkspace />;
    case "settings":
      return <SettingsWorkspace />;
    case "diagnostics":
      return <DiagnosticsWorkspace />;
    case "entrypoints":
      return <EntryPointsWorkspace />;
    case "knowledge":
      return <KnowledgeBaseWorkspace />;
    case "execution-memory":
      return <ExecutionMemoryWorkspace />;
    default:
      return <EditorWorkspace />;
  }
}
