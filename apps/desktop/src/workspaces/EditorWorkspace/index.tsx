import { useQuery, useQueryClient } from "@tanstack/react-query";

import { Loader2, X, ChevronRight, SplitSquareHorizontal, FileCode, FileText, Terminal, Save } from "lucide-react";

import { useState } from "react";

import { Panel, PanelGroup, PanelResizeHandle } from "react-resizable-panels";

import { api } from "@/api/client";

import { ShellPanels } from "@/design-system/ShellPanels";

import { EmptyState } from "@/design-system/EmptyState";

import { cn } from "@/lib/utils";

import { useWorkspaceStore } from "@/stores/workspaceStore";

import { openEntityInEditor } from "@/lib/workspaceActions";

import { showToast } from "@/lib/toast";

import { FlowViewerFrame } from "@/components/FlowViewerFrame";

import { MonacoPane } from "@/components/MonacoPane";

import { BottomPanelTabs } from "@/shell/BottomPanel";

import { Button } from "@/design-system/Button";



function fileIcon(ext: string) {

  if (ext === "jcl" || ext === "proc") return Terminal;

  if (ext === "cpy" || ext === "copy") return FileText;

  return FileCode;

}



export function EditorWorkspace() {

  const projectId = useWorkspaceStore((s) => s.projectId)!;

  const tabs = useWorkspaceStore((s) => s.openTabs);

  const activePath = useWorkspaceStore((s) => s.activeTabPath);

  const closeTab = useWorkspaceStore((s) => s.closeTab);

  const setActiveTab = useWorkspaceStore((s) => s.setActiveTab);

  const mode = useWorkspaceStore((s) => s.editorMode);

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

    queryKey: ["viewer", projectId, activePath],

    queryFn: () => api.viewer(projectId, activePath!),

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

      <div className="border-b border-white/[0.06] px-4 py-3">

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

                    activePath === f.path ? "bg-white/[0.06] text-cx-text" : "text-cx-muted hover:bg-white/[0.04] hover:text-cx-text",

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

      <div className="border-t border-white/[0.06] p-3 max-h-48 overflow-auto">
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
                  className="w-full truncate rounded px-1 py-0.5 text-left font-mono text-[10px] text-cx-muted hover:bg-white/[0.04] hover:text-cx-text"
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

    <div className="flex h-full flex-col">

      <div className="flex items-center border-b border-white/[0.06] bg-surface-panel/80">

        <div className="flex flex-1 overflow-x-auto">

          {tabs.map((tab) => (

            <button

              key={tab.path}

              type="button"

              className={cn(

                "group relative flex max-w-[200px] items-center gap-2 border-r border-white/[0.04] px-4 py-2.5 text-xs transition-colors",

                activePath === tab.path ? "bg-surface-workspace text-cx-text" : "text-cx-muted hover:bg-white/[0.03] hover:text-cx-text",

              )}

              onClick={() => setActiveTab(tab.path)}

            >

              {activePath === tab.path && <span className="absolute inset-x-0 top-0 h-0.5 bg-white/60" />}

              <span className="truncate font-mono">{tab.name}{tab.dirty ? " •" : ""}</span>

              <X

                size={12}

                className="shrink-0 rounded opacity-0 transition-all hover:bg-white/10 group-hover:opacity-100"

                onClick={(e) => { e.stopPropagation(); closeTab(tab.path); }}

              />

            </button>

          ))}

        </div>

        <button
          type="button"
          onClick={() => setEditorReadOnly(!editorReadOnly)}
          className={cn("border-l border-white/[0.06] px-3 py-2.5 text-xs text-cx-muted hover:text-cx-text", !editorReadOnly && "text-cx-text")}
          title="Toggle edit mode"
        >
          {editorReadOnly ? "Read" : "Edit"}
        </button>
        {active?.dirty && (
          <Button variant="secondary" size="sm" className="mx-2" onClick={handleSave} disabled={saving} icon={<Save size={12} />}>
            Save
          </Button>
        )}

        <button

          type="button"

          onClick={() => setSplitEditor(!splitEditor)}

          className={cn("border-l border-white/[0.06] px-3 py-2.5 text-cx-muted transition-colors hover:text-cx-text", splitEditor && "text-cx-text bg-white/60/5")}

          title="Split editor"

        >

          <SplitSquareHorizontal size={16} />

        </button>

        {active && (

          <div className="flex shrink-0 border-l border-white/[0.06] bg-surface-raised/30 p-0.5">

            {(["code", "analysis"] as const).map((m) => (

              <button

                key={m}

                type="button"

                className={cn(

                  "rounded-md px-3 py-1.5 text-xs font-medium capitalize transition-colors",

                  mode === m ? "bg-white/60/15 text-cx-text" : "text-cx-muted hover:text-cx-text",

                )}

                onClick={() => setEditorMode(m)}

              >

                {m}

              </button>

            ))}

          </div>

        )}

      </div>

      {active && (

        <div className="flex items-center gap-1 border-b border-white/[0.04] bg-surface-raised/20 px-4 py-1.5 font-mono text-[10px] text-cx-muted">

          <span>estate</span><ChevronRight size={10} /><span>{active.ext}</span><ChevronRight size={10} /><span className="text-cx-text">{active.name}</span>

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

            <PanelResizeHandle className="w-px bg-white/60/30" />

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

        ) : viewerData ? (

          <FlowViewerFrame html={viewerData.html} />

        ) : null}

      </div>

    </div>

  );



  const bottom = (
    <BottomPanelTabs tabs={[{ id: "problems", label: "Problems" }, { id: "output", label: "Output" }, { id: "references", label: "References" }]} active={bottomTab} onChange={setBottomTab}>
      {bottomTab === "problems" && <p className="text-xs text-cx-muted">No problems detected in current file.</p>}
      {bottomTab === "output" && <p className="font-mono text-xs text-cx-success/80">Legacy Studio — ready · {active?.name ?? "no file"}</p>}
      {bottomTab === "references" && (
        <ul className="space-y-1 font-mono text-xs max-h-40 overflow-auto">
          {(refs?.dependencies ?? []).map((d, i) => (
            <li key={`d-${i}`} className="rounded px-2 py-1 hover:bg-white/[0.03] cursor-pointer" onClick={() => {
              setGraphCenter({ kind: String(d.kind ?? "program"), name: String(d.name ?? "") });
              setActiveWorkspace("dependency");
            }}>
              dep → {String(d.name ?? d.id ?? "")}
            </li>
          ))}
          {(refs?.dependents ?? []).map((d, i) => (
            <li key={`u-${i}`} className="rounded px-2 py-1 hover:bg-white/[0.03] cursor-pointer" onClick={() => {
              setGraphCenter({ kind: String(d.kind ?? "program"), name: String(d.name ?? "") });
              setActiveWorkspace("dependency");
            }}>
              used by ← {String(d.name ?? d.id ?? "")}
            </li>
          ))}
          {!activePath && <li className="text-cx-muted">Open a file to view references.</li>}
          {activePath && !refs?.dependencies?.length && !refs?.dependents?.length && (
            <li className="text-cx-muted">No estate references for this file.</li>
          )}
        </ul>
      )}
    </BottomPanelTabs>
  );



  return (

    <ShellPanels left={left} center={editorContent} bottom={bottom} background="editor" bottomOpen rightOpen={false} />

  );

}


