import { createPortal } from "react-dom";
import { X } from "lucide-react";

import type { JclFlowGraph } from "@/api/client";

import { JclFlowEngine } from "./JclFlowEngine";
import type { JclFlowFilters } from "./types";

interface JclFlowFullscreenProps {
  open: boolean;
  onClose: () => void;
  graph: JclFlowGraph;
  filters: JclFlowFilters;
  jobName?: string;
  onNodeNavigate?: (line: number) => void;
  onOpenRelated?: (externalKey: string, label?: string) => void;
}

export function JclFlowFullscreen({
  open,
  onClose,
  graph,
  filters,
  jobName,
  onNodeNavigate,
  onOpenRelated,
}: JclFlowFullscreenProps) {
  if (!open) return null;

  return createPortal(
    <div className="fixed inset-0 z-[100] flex flex-col bg-surface-workspace">
      <div className="flex items-center justify-between border-b border-overlay px-4 py-2">
        <span className="font-mono text-sm font-medium text-cx-text">{jobName ?? "JCL Analysis"}</span>
        <button type="button" className="rounded-lg p-2 text-cx-muted hover:bg-overlay-muted hover:text-cx-text" onClick={onClose}>
          <X size={18} />
        </button>
      </div>
      <div className="min-h-0 flex-1">
        <JclFlowEngine
          graph={graph}
          filters={filters}
          onNodeNavigate={onNodeNavigate}
          onOpenRelated={onOpenRelated}
          showMinimap
          showLegend
        />
      </div>
    </div>,
    document.body,
  );
}
