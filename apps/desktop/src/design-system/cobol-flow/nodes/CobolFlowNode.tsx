import { Handle, Position, type NodeProps } from "@xyflow/react";

import { cn } from "@/lib/utils";

import type { CobolFlowNodeData } from "../types";

export function CobolFlowNode({ data, selected }: NodeProps) {
  const d = data as CobolFlowNodeData;
  const isDecision = d.shape === "decision" || d.type === "decision";

  return (
    <div
      className={cn(
        "relative h-full w-full overflow-hidden border transition-shadow duration-200",
        isDecision ? "" : "rounded-lg",
        selected && "ring-2 ring-interactive/60",
      )}
      style={{
        background: d.fill,
        borderColor: selected ? "var(--color-interactive)" : "var(--graph-node-border)",
        boxShadow: selected ? "var(--graph-node-selected-glow)" : "var(--graph-node-shadow)",
        clipPath: isDecision ? "polygon(50% 0%, 100% 50%, 50% 100%, 0% 50%)" : undefined,
      }}
    >
      {!isDecision && (
        <span
          className="absolute bottom-0 left-0 top-0 w-1 rounded-l-lg"
          style={{ background: d.accent ?? d.stroke }}
        />
      )}
      {isDecision && (
        <span
          className="pointer-events-none absolute inset-0"
          style={{
            clipPath: "polygon(50% 0%, 100% 50%, 50% 100%, 0% 50%)",
            border: `2px solid ${d.accent ?? d.stroke}`,
          }}
        />
      )}
      <Handle type="target" position={Position.Left} id="left" className="!h-1.5 !w-1.5 !border-0 !bg-overlay-accent" />
      {d.cat === "para" && (
        <Handle
          type="source"
          position={Position.Left}
          id="copy-out"
          className="!h-1 !w-1 !border-0 !bg-transparent !opacity-0"
        />
      )}
      <div className={cn("flex h-full flex-col px-2 py-1 pl-2.5", isDecision && "items-center justify-center text-center pl-2")}>
        {d.sub && (
          <span className="truncate text-[8px] font-semibold uppercase tracking-wider" style={{ color: d.subColor }}>
            {d.sub}
          </span>
        )}
        <span
          className={cn("truncate font-mono font-medium leading-tight", d.cat === "res" ? "text-[10px]" : "text-[11px]")}
          style={{ color: d.textColor }}
          title={d.label}
        >
          {d.label}
        </span>
        {d.detail && (
          <span className="truncate text-[9px]" style={{ color: d.subColor }}>
            {d.detail}
          </span>
        )}
      </div>
      <Handle type="source" position={Position.Right} id="right" className="!h-1.5 !w-1.5 !border-0 !bg-overlay-accent" />
      {(d.type === "copy" || d.shape === "copy") && (
        <Handle
          type="target"
          position={Position.Right}
          id="copy-in"
          className="!h-1 !w-1 !border-0 !bg-transparent !opacity-0"
        />
      )}
    </div>
  );
}

export const cobolNodeTypes = { cobolFlow: CobolFlowNode };
