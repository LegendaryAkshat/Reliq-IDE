import { Handle, Position, type NodeProps } from "@xyflow/react";
import { Minus } from "lucide-react";

import { cn } from "@/lib/utils";

import type { JclFlowNodeData } from "../types";

export function JclFlowNode({ data, selected, id }: NodeProps) {
  const d = data as JclFlowNodeData;

  return (
    <div
      className={cn(
        "relative h-full w-full overflow-hidden rounded-lg border transition-shadow duration-200",
        selected && "ring-2 ring-interactive/60",
      )}
      style={{
        background: d.fill,
        borderColor: selected ? "var(--color-interactive)" : (d.borderColor ?? d.stroke),
        boxShadow: selected ? "var(--graph-node-selected-glow)" : "var(--graph-node-shadow)",
      }}
      title={d.tooltip}
    >
      <span className="absolute bottom-0 left-0 top-0 w-1 rounded-l-lg" style={{ background: d.stroke }} />
      {d.hasChildren && (
        <button
          type="button"
          className="nodrag nopan absolute right-1 top-1 z-10 flex h-4 w-4 items-center justify-center rounded border border-overlay-strong bg-surface-card/90 text-cx-muted hover:text-cx-text"
          data-collapse-toggle={id}
          onClick={(e) => e.stopPropagation()}
          title="Collapse/expand children"
        >
          <Minus size={10} />
        </button>
      )}
      <Handle type="target" position={Position.Left} id="left" className="!h-1.5 !w-1.5 !border-0 !bg-overlay-accent" />
      <div className="flex h-full flex-col justify-center px-2 py-1 pl-2.5 pr-5">
        {d.nodeType && (
          <span className="truncate text-[8px] font-semibold uppercase tracking-wider" style={{ color: d.subColor }}>
            {d.nodeType.replace(/_/g, " ")}
          </span>
        )}
        <span
          className="truncate font-mono text-[11px] font-medium leading-tight"
          style={{ color: d.textColor }}
          title={d.label}
        >
          {d.label}
        </span>
        {d.subtitle && (
          <span className="truncate text-[9px]" style={{ color: d.subColor }}>
            {d.subtitle}
          </span>
        )}
      </div>
      <Handle type="source" position={Position.Right} id="right" className="!h-1.5 !w-1.5 !border-0 !bg-overlay-accent" />
    </div>
  );
}

export const jclNodeTypes = { jclFlow: JclFlowNode };
