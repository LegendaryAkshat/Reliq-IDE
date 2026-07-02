import { useQuery, useQueryClient } from "@tanstack/react-query";
import { Loader2, RefreshCw } from "lucide-react";

import { api, ApiError, type CobolFlowGraph, type JclFlowGraph, type ViewerResponse } from "@/api/client";
import { FlowViewerFrame } from "@/components/FlowViewerFrame";
import { Button } from "@/design-system/Button";
import { EmptyState } from "@/design-system/EmptyState";
import { CobolFlowView } from "@/design-system/cobol-flow";
import { useFlowGraphNavigation } from "@/design-system/graph/shared";
import { JclFlowView } from "@/design-system/jcl-flow";
import type { EditorAnalysisKind } from "@/lib/editorAnalysis";

function JclAnalysisContent({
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

function normalizeCobolGraph(graph: CobolFlowGraph | null | undefined): CobolFlowGraph {
  return {
    ...graph,
    nodes: graph?.nodes ?? [],
    edges: graph?.edges ?? [],
  } as CobolFlowGraph;
}

function normalizeJclGraph(graph: JclFlowGraph | null | undefined): JclFlowGraph {
  return {
    ...graph,
    nodes: graph?.nodes ?? [],
    edges: graph?.edges ?? [],
  } as JclFlowGraph;
}

interface EditorAnalysisPanelProps {
  projectId: string;
  activePath: string;
  theme: string;
  analysisKind: Exclude<EditorAnalysisKind, null>;
  programName?: string;
  onNavigateToLine: (line: number) => void;
}

export function EditorAnalysisPanel({
  projectId,
  activePath,
  theme,
  analysisKind,
  programName,
  onNavigateToLine,
}: EditorAnalysisPanelProps) {
  const qc = useQueryClient();

  const { data: viewerData, isPending, isLoading, isError, error, isFetching } = useQuery({
    queryKey: ["viewer", projectId, activePath, theme],
    queryFn: () => api.viewer(projectId, activePath, theme),
    enabled: !!projectId && !!activePath,
  });

  const loading = isPending || isLoading || isFetching;

  function retryLoad() {
    void qc.invalidateQueries({ queryKey: ["viewer", projectId, activePath, theme] });
    void qc.fetchQuery({
      queryKey: ["viewer", projectId, activePath, theme],
      queryFn: () => api.viewer(projectId, activePath, theme),
    });
  }

  if (loading && !viewerData) {
    return (
      <div className="flex h-full flex-col items-center justify-center gap-2 text-cx-muted">
        <Loader2 className="animate-spin" size={28} />
        <p className="text-sm">Building flow analysis…</p>
      </div>
    );
  }

  if (isError) {
    const message = error instanceof ApiError ? error.message : error instanceof Error ? error.message : "Analysis failed";
    return (
      <div className="flex h-full flex-col items-center justify-center gap-4 px-8 text-center">
        <p className="text-sm text-cx-danger">{message}</p>
        <Button variant="secondary" size="sm" icon={<RefreshCw size={14} />} onClick={retryLoad}>
          Retry
        </Button>
      </div>
    );
  }

  if (!viewerData) {
    return (
      <EmptyState
        title="No analysis data"
        description="Could not load analysis for this file."
        actions={
          <Button variant="secondary" size="sm" onClick={retryLoad}>
            Retry
          </Button>
        }
      />
    );
  }

  return (
    <AnalysisContent
      viewerData={viewerData}
      analysisKind={analysisKind}
      programName={programName}
      onNavigateToLine={onNavigateToLine}
      onRebuild={retryLoad}
    />
  );
}

function AnalysisContent({
  viewerData,
  analysisKind,
  programName,
  onNavigateToLine,
  onRebuild,
}: {
  viewerData: ViewerResponse;
  analysisKind: Exclude<EditorAnalysisKind, null>;
  programName?: string;
  onNavigateToLine: (line: number) => void;
  onRebuild: () => void;
}) {
  const kind = viewerData.kind;
  const graph = viewerData.graph;
  const nodeCount =
    kind === "cobol"
      ? (graph as CobolFlowGraph | null)?.nodes?.length ?? 0
      : kind === "jcl"
        ? (graph as JclFlowGraph | null)?.nodes?.length ?? 0
        : 0;

  if (kind === "cobol" && analysisKind === "cobol") {
    if (nodeCount > 0) {
      return (
        <CobolFlowView
          graph={normalizeCobolGraph(graph as CobolFlowGraph)}
          programName={programName}
          onNavigateToLine={onNavigateToLine}
        />
      );
    }
    return (
      <AnalysisEmpty
        title="No COBOL flow nodes"
        summaryHtml={viewerData.summary_html}
        onRebuild={onRebuild}
      />
    );
  }

  if (kind === "jcl" && analysisKind === "jcl") {
    if (nodeCount > 0) {
      return (
        <JclAnalysisContent
          graph={normalizeJclGraph(graph as JclFlowGraph)}
          summaryHtml={viewerData.summary_html}
          jobName={programName}
          onNavigateToLine={onNavigateToLine}
        />
      );
    }
    return (
      <AnalysisEmpty
        title="No JCL flow nodes"
        summaryHtml={viewerData.summary_html}
        onRebuild={onRebuild}
      />
    );
  }

  if (viewerData.html) {
    return <FlowViewerFrame html={viewerData.html} />;
  }

  return (
    <AnalysisEmpty
      title="Analysis unavailable"
      description="This file type does not have a structured flow view."
      onRebuild={onRebuild}
    />
  );
}

function AnalysisEmpty({
  title,
  description,
  summaryHtml,
  onRebuild,
}: {
  title: string;
  description?: string;
  summaryHtml?: string | null;
  onRebuild: () => void;
}) {
  return (
    <div className="flex h-full flex-col overflow-auto p-6">
      <EmptyState
        title={title}
        description={description ?? "Try rebuilding the analysis index or re-opening the file."}
        actions={
          <Button variant="secondary" size="sm" icon={<RefreshCw size={14} />} onClick={onRebuild}>
            Rebuild analysis
          </Button>
        }
      />
      {summaryHtml && (
        <div
          className="mt-6 rounded-xl border border-overlay bg-surface-card p-4 text-sm prose prose-sm max-w-none dark:prose-invert"
          dangerouslySetInnerHTML={{ __html: summaryHtml }}
        />
      )}
    </div>
  );
}
