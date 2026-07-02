import { useEffect } from "react";
import { Loader2, X } from "lucide-react";
import { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { api } from "@/api/client";
import { EditorAnalysisPanel } from "@/components/EditorAnalysisPanel";
import { MarkdownPreviewPanel } from "@/components/MarkdownPreviewPanel";
import { cn } from "@/lib/utils";
import { editorAnalysisKind, editorSecondaryTabLabel, isValidEditorModeForExt } from "@/lib/editorAnalysis";
import { useWorkspaceStore } from "@/stores/workspaceStore";
import { useSettingsStore } from "@/stores/settingsStore";
import { MonacoPane } from "./MonacoPane";

export function EditorArea() {
  const projectId = useWorkspaceStore((s) => s.projectId)!;
  const tabs = useWorkspaceStore((s) => s.openTabs);
  const activePath = useWorkspaceStore((s) => s.activeTabPath);
  const closeTab = useWorkspaceStore((s) => s.closeTab);
  const setActiveTab = useWorkspaceStore((s) => s.setActiveTab);
  const mode = useWorkspaceStore((s) => s.editorMode);
  const theme = useSettingsStore((s) => s.theme);
  const setEditorMode = useWorkspaceStore((s) => s.setEditorMode);
  const tabContents = useWorkspaceStore((s) => s.tabContents);
  const [revealLine, setRevealLine] = useState<number | undefined>();

  const active = tabs.find((t) => t.path === activePath);
  const analysisKind = editorAnalysisKind(active?.ext ?? "");
  const secondaryTabLabel = editorSecondaryTabLabel(active?.ext ?? "");

  useEffect(() => {
    if (!active?.ext || isValidEditorModeForExt(mode, active.ext)) return;
    setEditorMode("code");
  }, [activePath, active?.ext, mode, setEditorMode]);

  const { data: fileData, isLoading: fileLoading } = useQuery({
    queryKey: ["file", projectId, activePath],
    queryFn: () => api.file(projectId, activePath!),
    enabled: !!projectId && !!activePath,
  });

  const editorContent = activePath
    ? (tabContents[activePath] ?? fileData?.content ?? "")
    : "";

  if (!tabs.length) {
    return (
      <div className="flex h-full flex-col items-center justify-center gap-3 text-cx-muted animate-fade-in">
        <p className="text-lg font-medium text-cx-text">No file open</p>
        <p className="text-sm">Select a file from the explorer or press Ctrl+K to open</p>
      </div>
    );
  }

  return (
    <div className="flex h-full flex-col">
      <div className="flex items-center border-b border-cx-border bg-cx-surface">
        <div className="flex flex-1 overflow-x-auto">
          {tabs.map((tab) => (
            <button
              key={tab.path}
              type="button"
              className={cn(
                "group flex max-w-[200px] items-center gap-2 border-r border-cx-border px-3 py-2 text-sm",
                activePath === tab.path ? "bg-cx-bg text-cx-accent" : "text-cx-muted hover:bg-cx-raised",
              )}
              onClick={() => setActiveTab(tab.path)}
            >
              <span className="truncate">{tab.name}</span>
              <X
                size={14}
                className="shrink-0 opacity-0 group-hover:opacity-100"
                onClick={(e) => {
                  e.stopPropagation();
                  closeTab(tab.path);
                }}
              />
            </button>
          ))}
        </div>
        {active && (
          <div className="flex shrink-0 border-l border-cx-border">
            <button
              type="button"
              className={cn("px-4 py-2 text-xs font-semibold", mode === "code" ? "text-cx-accent" : "text-cx-muted")}
              onClick={() => setEditorMode("code")}
            >
              Code
            </button>
            {secondaryTabLabel && (
              <button
                type="button"
                className={cn(
                  "px-4 py-2 text-xs font-semibold",
                  mode === "analysis" || mode === "preview" ? "text-cx-accent" : "text-cx-muted",
                )}
                onClick={() => setEditorMode(secondaryTabLabel === "Preview" ? "preview" : "analysis")}
              >
                {secondaryTabLabel}
              </button>
            )}
          </div>
        )}
      </div>
      <div className="min-h-0 flex-1">
        {!active ? null : mode === "code" ? (
          fileLoading ? (
            <div className="flex h-full items-center justify-center">
              <Loader2 className="animate-spin text-cx-muted" />
            </div>
          ) : fileData ? (
            <MonacoPane content={fileData.content} ext={active.ext} path={active.path} revealLine={revealLine} />
          ) : null
        ) : mode === "preview" && activePath && fileData ? (
          <MarkdownPreviewPanel content={editorContent} fileName={active.name} />
        ) : analysisKind !== null && activePath ? (
          <EditorAnalysisPanel
            projectId={projectId}
            activePath={activePath}
            theme={theme}
            analysisKind={analysisKind}
            programName={active?.name?.replace(/\.[^.]+$/, "")}
            onNavigateToLine={(line) => {
              setEditorMode("code");
              setRevealLine(line);
            }}
          />
        ) : null}
      </div>
    </div>
  );
}
