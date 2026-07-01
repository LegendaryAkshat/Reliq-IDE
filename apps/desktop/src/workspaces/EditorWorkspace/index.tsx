import { useQuery, useQueryClient } from "@tanstack/react-query";

import { Loader2, X, ChevronRight, SplitSquareHorizontal, FileCode, FileText, Terminal, Save } from "lucide-react";

import { useState } from "react";

import { Panel, PanelGroup, PanelResizeHandle } from "react-resizable-panels";

import { api, type CobolFlowGraph, type JclFlowGraph } from "@/api/client";

import { ShellPanels } from "@/design-system/ShellPanels";

import { EmptyState } from "@/design-system/EmptyState";

import { cn } from "@/lib/utils";

import { useWorkspaceStore } from "@/stores/workspaceStore";
import { useSettingsStore } from "@/stores/settingsStore";

import { openEntityInEditor } from "@/lib/workspaceActions";

import { showToast } from "@/lib/toast";

import { FlowViewerFrame } from "@/components/FlowViewerFrame";

import { CobolFlowView } from "@/design-system/cobol-flow";
import { useFlowGraphNavigation } from "@/design-system/graph/shared";
import { JclFlowView } from "@/design-system/jcl-flow";

import { MonacoPane } from "@/components/MonacoPane";

import { BottomPanelTabs } from "@/shell/BottomPanel";

import { Button } from "@/design-system/Button";

import { ReferenceList, mapFileReferenceRow } from "@/design-system/ReferenceList";



function fileIcon(ext: string) {

  if (ext === "jcl" || ext === "proc") return Terminal;

  if (ext === "cpy" || ext === "copy") return FileText;

  return FileCode;

}



function JclAnalysisPanel({
  graph,
  summaryHtml,
  jobName,
  onNavigateToLine,
}: {
  graph: JclFlowGraph;
  summaryHtml?: string | null;
  jobName?: string;
  onNavigateToLine: (line: number) => void;
}) {
  const { openRelatedFile, openRelatedPath } = useFlowGraphNavigation({
    extMap: graph.extMap,
    onNavigateToLine,
  });

  return (
    <JclFlowView
      graph={graph}
      summaryHtml={summaryHtml}
      jobName={jobName}
      onNavigateToLine={onNavigateToLine}
      onOpenRelatedFile={openRelatedFile}
      onOpenRelatedPath={openRelatedPath}
    />
  );
}



export function EditorWorkspace() {

  const projectId = useWorkspaceStore((s) => s.projectId)!;

  const tabs = useWorkspaceStore((s) => s.openTabs);

  const activePath = useWorkspaceStore((s) => s.activeTabPath);

  const closeTab = useWorkspaceStore((s) => s.closeTab);

  const setActiveTab = useWorkspaceStore((s) => s.setActiveTab);

  const mode = useWorkspaceStore((s) => s.editorMode);
  const theme = useSettingsStore((s) => s.theme);

  const setEditorMode = useWorkspaceStore((s) => s.setEditorMode);

  const splitEditor = useWorkspaceStore((s) => s.splitEditor);

  const setSplitEditor = useWorkspaceStore((s) => s.setSplitEditor);

  const bottomTab = useWorkspaceStore((s) => s.bottomPanelTab);

  const setBottomTab = useWorkspaceStore((s) => s.setBottomPanelTab);

  const openFile = useWorkspaceStore((s) => s.openFile);
  const setActiveWorkspace = useWorkspaceStore((s) => s.setActiveWorkspace);
  const setPrefilledSearchQuery = useWorkspaceStore((s) => s.setPrefilledSearchQuery);
  const tabContents = useWorkspaceStore((s) => s.tabContents);
  const setTabContent = useWorkspaceStore((s) => s.setTabContent);
  const markTabDirty = useWorkspaceStore((s) => s.markTabDirty);
  const editorReadOnly = useWorkspaceStore((s) => s.editorReadOnly);
  const setEditorReadOnly = useWorkspaceStore((s) => s.setEditorReadOnly);
  const setGraphCenter = useWorkspaceStore((s) => s.setGraphCenter);
  const qc = useQueryClient();
  const [revealLine, setRevealLine] = useState<number | undefined>();
  const [saving, setSaving] = useState(false);



  const active = tabs.find((t) => t.path === activePath);



  const { data: fileData, isLoading: fileLoading } = useQuery({

    queryKey: ["file", projectId, activePath],

    queryFn: () => api.file(projectId, activePath!),

    enabled: !!projectId && !!activePath,

  });



  const { data: viewerData, isLoading: viewerLoading } = useQuery({

    queryKey: ["viewer", projectId, activePath, theme],

    queryFn: () => api.viewer(projectId, activePath!, theme),

    enabled: !!projectId && !!activePath && mode === "analysis",

  });



  const { data: tree } = useQuery({
    queryKey: ["tree", projectId],
    queryFn: () => api.tree(projectId),
    enabled: !!projectId,
  });

  const { data: outline } = useQuery({
    queryKey: ["outline", projectId, activePath],
    queryFn: () => api.fileOutline(projectId, activePath!),
    enabled: !!projectId && !!activePath,
  });

  const { data: refs } = useQuery({
    queryKey: ["file-refs", projectId, activePath],
    queryFn: () => api.fileReferences(projectId, activePath!),
    enabled: !!projectId && !!activePath && bottomTab === "references",
  });

  const editorContent_text = activePath
    ? (tabContents[activePath] ?? fileData?.content ?? "")
    : "";

  async function handleSave() {
    if (!activePath || !projectId) return;
    setSaving(true);
    try {
      await api.saveFile(projectId, activePath, editorContent_text);
      markTabDirty(activePath, false);
      qc.invalidateQueries({ queryKey: ["file", projectId, activePath] });
      showToast("File saved", "success");
    } catch (e) {
      showToast(e instanceof Error ? e.message : "Save failed", "error");
    } finally {
      setSaving(false);
    }
  }

  function handleEditorChange(value: string) {
    if (!activePath) return;
    setTabContent(activePath, value);
    markTabDirty(activePath, value !== fileData?.content);
  }

  function handleSuggestion(s: string) {
    if (s.toLowerCase().includes("search")) {
      setPrefilledSearchQuery("business logic");
      setActiveWorkspace("search");
      return;
    }
    if (s.toLowerCase().includes("jcl")) {
      const jclFile = tree?.groups.find((g) => g.ext === "jcl")?.files[0];
      if (jclFile) {
        openFile({ path: jclFile.path, name: jclFile.name, ext: "jcl" });
        return;
      }
    }
    const target = s.replace(/^Open\s+/i, "").trim();
    if (openEntityInEditor(tree?.groups, target, "program", openFile)) return;
    showToast(`Could not find file matching "${target}"`, "warning");
  }



  const left = (

    <div className="flex h-full flex-col">

      <div className="border-b border-overlay px-4 py-3">

        <h2 className="text-[11px] font-semibold uppercase tracking-wider text-cx-muted">Project Explorer</h2>

      </div>

      <div className="flex-1 overflow-auto p-2">

        {tree?.groups.map((g) => (

          <div key={g.ext} className="mb-3">

            <div className="px-2 py-1.5 text-[10px] font-semibold uppercase tracking-wider text-cx-muted">{g.label}</div>

            {g.files.slice(0, 30).map((f) => {

              const Icon = fileIcon(g.ext);

              return (

                <button

                  key={f.path}

                  type="button"

                  onClick={() => openFile({ path: f.path, name: f.name, ext: g.ext })}

                  className={cn(

                    "flex w-full items-center gap-2 truncate rounded-md px-2 py-1.5 text-left text-xs transition-colors",

                    activePath === f.path ? "bg-overlay-muted text-cx-text" : "text-cx-muted hover:bg-overlay-hover hover:text-cx-text",

                  )}

                >

                  <Icon size={13} className="shrink-0 opacity-60" />

                  <span className="truncate font-mono">{f.name}</span>

                </button>

              );

            })}

          </div>

        ))}

      </div>

      <div className="border-t border-overlay p-3 max-h-48 overflow-auto">
        <div className="text-[10px] font-semibold uppercase tracking-wider text-cx-muted mb-1">Outline</div>
        {!outline?.symbols?.length ? (
          <p className="text-xs text-cx-muted px-1">Select a COBOL/JCL file</p>
        ) : (
          <ul className="space-y-0.5">
            {outline.symbols.map((s, i) => (
              <li key={i}>
                <button
                  type="button"
                  onClick={() => setRevealLine(s.line || 1)}
                  className="w-full truncate rounded px-1 py-0.5 text-left font-mono text-[10px] text-cx-muted hover:bg-overlay-hover hover:text-cx-text"
                >
                  {s.kind}: {s.name}
                </button>
              </li>
            ))}
          </ul>
        )}
      </div>

    </div>

  );



  const editorContent = !tabs.length ? (

    <EmptyState
      title="No file open"
      description="Select from explorer or press Ctrl+K to open a file"
      aiSuggestions={["Open entry program source", "Browse JCL jobs", "Search business logic"]}
      onSuggestionClick={handleSuggestion}
    />

  ) : (

    <div className="flex h-full min-w-0 flex-col">

      <div className="flex min-w-0 items-center border-b border-overlay bg-surface-panel/80">

        <div className="flex min-w-0 flex-1 overflow-x-auto">

          {tabs.map((tab) => (

            <button

              key={tab.path}

              type="button"

              className={cn(

                "group relative flex max-w-[200px] items-center gap-2 border-r border-overlay px-4 py-2.5 text-xs transition-colors",

                activePath === tab.path ? "bg-surface-workspace text-cx-text" : "text-cx-muted hover:bg-overlay-subtle hover:text-cx-text",

              )}

              onClick={() => setActiveTab(tab.path)}

            >

              {activePath === tab.path && <span className="absolute inset-x-0 top-0 h-0.5 bg-interactive" />}

              <span className="truncate font-mono">{tab.name}{tab.dirty ? " •" : ""}</span>

              <X

                size={12}

                className="shrink-0 rounded opacity-0 transition-all hover:bg-overlay-muted group-hover:opacity-100"

                onClick={(e) => { e.stopPropagation(); closeTab(tab.path); }}

              />

            </button>

          ))}

        </div>

      </div>

      {active && (

        <div className="flex min-w-0 items-center gap-2 border-b border-overlay bg-surface-raised/20 px-4 py-1.5">

          <div className="flex shrink-0 items-center gap-1">
            <div className="flex shrink-0 gap-0.5 rounded-lg border border-overlay-strong bg-overlay-subtle p-0.5">
              {(["code", "analysis"] as const).map((m) => (
                <button
                  key={m}
                  type="button"
                  className={cn(
                    "rounded-md px-3 py-1.5 text-xs font-medium transition-colors",
                    mode === m ? "bg-interactive-muted text-interactive" : "text-cx-muted hover:text-cx-text",
                  )}
                  onClick={() => setEditorMode(m)}
                >
                  {m === "code" ? "Source" : "Analysis"}
                </button>
              ))}
            </div>

            <div className="h-5 w-px bg-overlay-muted" />

            <button
              type="button"
              onClick={() => setEditorReadOnly(!editorReadOnly)}
              className={cn(
                "rounded-md px-2.5 py-1.5 text-xs text-cx-muted transition-colors hover:text-cx-text",
                !editorReadOnly && "text-cx-text",
              )}
              title="Toggle edit mode"
            >
              {editorReadOnly ? "Read" : "Edit"}
            </button>
            {active.dirty && (
              <Button variant="secondary" size="sm" onClick={handleSave} disabled={saving} icon={<Save size={12} />}>
                Save
              </Button>
            )}
            <button
              type="button"
              onClick={() => setSplitEditor(!splitEditor)}
              className={cn(
                "rounded-md px-2 py-1.5 text-cx-muted transition-colors hover:text-cx-text",
                splitEditor && "bg-overlay-hover text-cx-text",
              )}
              title="Split editor"
            >
              <SplitSquareHorizontal size={16} />
            </button>
          </div>

          <div className="flex min-w-0 flex-1 items-center gap-1 overflow-hidden text-[10px] text-cx-muted">
          <span className="shrink-0 uppercase tracking-wider">estate</span>
          <ChevronRight size={10} className="shrink-0 opacity-40" />
          <span className="shrink-0 uppercase tracking-wider">{active.ext}</span>
          <ChevronRight size={10} className="shrink-0 opacity-40" />
          <span className="truncate font-medium text-cx-text">{active.name}</span>
          </div>

        </div>

      )}

      <div className="flex-1 min-h-0 bg-surface-workspace">

        {fileLoading && mode === "code" && <div className="flex h-full items-center justify-center"><Loader2 className="animate-spin text-cx-muted" /></div>}

        {splitEditor && mode === "code" ? (

          <PanelGroup direction="horizontal" className="h-full">

            <Panel defaultSize={50} minSize={25}>

              {fileData && (
                <MonacoPane
                  path={activePath!}
                  content={editorContent_text}
                  ext={active?.ext ?? "cbl"}
                  readOnly={editorReadOnly}
                  onChange={handleEditorChange}
                  revealLine={revealLine}
                />
              )}

            </Panel>

            <PanelResizeHandle className="w-px bg-overlay-muted hover:bg-overlay-muted transition-colors duration-150" />

            <Panel defaultSize={50} minSize={25}>

              {fileData && (
                <MonacoPane path={activePath! + "#2"} content={editorContent_text} ext={active?.ext ?? "cbl"} readOnly={editorReadOnly} />
              )}

            </Panel>

          </PanelGroup>

        ) : mode === "code" && fileData ? (

          <MonacoPane
            path={activePath!}
            content={editorContent_text}
            ext={active?.ext ?? "cbl"}
            readOnly={editorReadOnly}
            onChange={handleEditorChange}
            revealLine={revealLine}
          />

        ) : viewerLoading ? (

          <div className="flex h-full items-center justify-center"><Loader2 className="animate-spin text-cx-muted" /></div>

        ) : viewerData?.graph && viewerData.kind === "cobol" ? (

          <CobolFlowView
            graph={viewerData.graph as CobolFlowGraph}
            programName={active?.name?.replace(/\.[^.]+$/, "")}
            onNavigateToLine={(line) => {
              setEditorMode("code");
              setRevealLine(line);
            }}
          />

        ) : viewerData?.graph && viewerData.kind === "jcl" ? (

          <JclAnalysisPanel
            graph={viewerData.graph as JclFlowGraph}
            summaryHtml={viewerData.summary_html}
            jobName={active?.name?.replace(/\.[^.]+$/, "")}
            onNavigateToLine={(line) => {
              setEditorMode("code");
              setRevealLine(line);
            }}
          />

        ) : viewerData ? (

          <FlowViewerFrame html={viewerData.html} />

        ) : null}

      </div>

    </div>

  );



  const bottom = (
    <BottomPanelTabs tabs={[{ id: "problems", label: "Problems" }, { id: "output", label: "Output" }, { id: "references", label: "References" }]} active={bottomTab} onChange={setBottomTab}>
      {bottomTab === "problems" && <p className="text-xs text-cx-muted">No problems detected in current file.</p>}
      {bottomTab === "output" && <p className="font-mono text-xs text-cx-success/80">Reliq — ready · {active?.name ?? "no file"}</p>}
      {bottomTab === "references" && (
        <ReferenceList
          dependencies={(refs?.dependencies ?? []).map((d) => mapFileReferenceRow(d, "dependency"))}
          dependents={(refs?.dependents ?? []).map((d) => mapFileReferenceRow(d, "dependent"))}
          onSelect={(item) => {
            if (!item.name.trim()) return;
            setGraphCenter({ kind: String(item.kind ?? "program"), name: item.name, id: item.id });
            setActiveWorkspace("dependency");
          }}
          emptyMessage={activePath ? "No estate references for this file." : "Open a file to view references."}
        />
      )}
    </BottomPanelTabs>
  );



  return (

    <ShellPanels left={left} center={editorContent} bottom={bottom} background="editor" bottomOpen rightOpen={false} />

  );

}


