import { useQuery } from "@tanstack/react-query";
import { Loader2, X } from "lucide-react";
import { useState } from "react";
import { api, type CobolFlowGraph, type JclFlowGraph } from "@/api/client";
import { CobolFlowView } from "@/design-system/cobol-flow";
import { useFlowGraphNavigation } from "@/design-system/graph/shared";
import { JclFlowView } from "@/design-system/jcl-flow";
import { cn } from "@/lib/utils";
import { useWorkspaceStore } from "@/stores/workspaceStore";
import { useSettingsStore } from "@/stores/settingsStore";
import { FlowViewerFrame } from "./FlowViewerFrame";
import { MonacoPane } from "./MonacoPane";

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

export function EditorArea() {
  const projectId = useWorkspaceStore((s) => s.projectId)!;
  const tabs = useWorkspaceStore((s) => s.openTabs);
  const activePath = useWorkspaceStore((s) => s.activeTabPath);
  const closeTab = useWorkspaceStore((s) => s.closeTab);
  const setActiveTab = useWorkspaceStore((s) => s.setActiveTab);
  const mode = useWorkspaceStore((s) => s.editorMode);
  const theme = useSettingsStore((s) => s.theme);
  const setEditorMode = useWorkspaceStore((s) => s.setEditorMode);
  const [revealLine, setRevealLine] = useState<number | undefined>();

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
            <button
              type="button"
              className={cn("px-4 py-2 text-xs font-semibold", mode === "analysis" ? "text-cx-accent" : "text-cx-muted")}
              onClick={() => setEditorMode("analysis")}
            >
              Analysis
            </button>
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
        ) : viewerLoading ? (
          <div className="flex h-full items-center justify-center">
            <Loader2 className="animate-spin text-cx-muted" />
          </div>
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
}
