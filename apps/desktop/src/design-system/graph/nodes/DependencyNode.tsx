import { Handle, Position, type NodeProps } from "@xyflow/react";
import { motion } from "framer-motion";
import { AlertTriangle, ChevronDown, ChevronRight } from "lucide-react";

import { cn } from "@/lib/utils";
import { useGraphStore } from "@/stores/graphStore";
import { useSettingsStore } from "@/stores/settingsStore";

import { getNodeTheme, isCriticalHealth } from "./nodeTheme";

export interface GraphNodeData {
  label: string;
  kind: string;
  health?: string;
  modified?: string | null;
  dependency_count?: number;
  is_center?: boolean;
  depth_from_center?: number;
  expandable?: boolean;
  child_count?: number;
  hidden_neighbor_count?: number;
  is_expanded?: boolean;
  faded?: boolean;
  highlighted?: boolean;
  flashing?: boolean;
  onExpand?: () => void;
  onCollapse?: () => void;
}

export function DependencyNode({ data, selected, id }: NodeProps) {
  const d = data as unknown as GraphNodeData;
  const appTheme = useSettingsStore((s) => s.theme);
  const theme = getNodeTheme(d.kind);
  const Icon = theme.icon;
  const flashNodeId = useGraphStore((s) => s.flashNodeId);
  const viewportZoom = useGraphStore((s) => s.viewport.zoom);
  const isFlashing = flashNodeId === id || d.flashing;
  const depth = d.depth_from_center ?? (d.is_center ? 0 : 1);
  const depthOpacity = depth === 0 ? 1 : depth === 1 ? 0.95 : depth === 2 ? 0.82 : 0.68;
  const showSubLabel = viewportZoom >= 0.45;
  const hiddenCount = d.hidden_neighbor_count ?? d.child_count ?? 0;
  const canExpand = Boolean(d.expandable && hiddenCount > 0 && !d.is_expanded);
  const canCollapse = Boolean(d.is_expanded && d.onCollapse);

  return (
    <motion.div
      key={appTheme}
      initial={{ opacity: 0, scale: 0.85 }}
      animate={{
        opacity: d.faded ? 0.2 : depthOpacity,
        scale: selected ? 1.04 : d.is_center ? 1.02 : 1,
      }}
      transition={{ type: "spring", stiffness: 400, damping: 28 }}
      className={cn(
        "graph-node relative min-w-[160px] max-w-[220px] rounded-xl border border-overlay-strong px-3 py-2.5",
        "backdrop-blur-md transition-shadow duration-300",
        theme.bg,
        selected && "graph-node-selected ring-2 ring-interactive/50",
        d.is_center && !selected && "ring-1 ring-interactive/25",
        d.highlighted && theme.glow,
        isFlashing && "graph-node-flash",
        "hover:scale-[1.04]",
      )}
      style={{
        backgroundImage: `linear-gradient(135deg, var(--graph-node-sheen) 0%, transparent 50%)`,
        boxShadow: selected ? `0 0 0 1px ${theme.accent}40, var(--graph-node-shadow-selected)` : "var(--graph-node-shadow)",
      }}
      onMouseEnter={(e) => {
        if (!selected) e.currentTarget.style.boxShadow = "var(--graph-node-hover-glow)";
      }}
      onMouseLeave={(e) => {
        if (!selected) e.currentTarget.style.boxShadow = "var(--graph-node-shadow)";
      }}
    >
      <div
        className={cn(
          "pointer-events-none absolute inset-0 rounded-xl opacity-60",
          "bg-gradient-to-br",
          theme.border,
        )}
        style={{ padding: 1, WebkitMask: "linear-gradient(#fff 0 0) content-box, linear-gradient(#fff 0 0)", WebkitMaskComposite: "xor", maskComposite: "exclude" }}
      />
      <Handle type="target" position={Position.Top} className="!h-2 !w-2 !border-0 !bg-overlay-accent" />
      <div className="relative flex items-start gap-2.5">
        <div
          className="flex h-8 w-8 shrink-0 items-center justify-center rounded-lg border border-overlay-strong"
          style={{ backgroundColor: `${theme.accent}18` }}
        >
          <Icon size={15} style={{ color: theme.accent }} />
        </div>
        <div className="min-w-0 flex-1">
          <div className="truncate text-xs font-semibold tracking-wide text-cx-text">{d.label}</div>
          {showSubLabel && (
            <div className="mt-0.5 text-[9px] font-medium uppercase tracking-widest text-cx-muted">{theme.label}</div>
          )}
        </div>
      </div>
      {canExpand && d.onExpand && (
        <button
          type="button"
          onClick={(e) => {
            e.stopPropagation();
            d.onExpand?.();
          }}
          className="absolute -bottom-2 left-1/2 z-10 flex -translate-x-1/2 items-center gap-0.5 rounded-full border border-interactive/30 bg-interactive-muted px-2 py-0.5 text-[9px] font-semibold text-interactive shadow-elevation-1 transition-colors hover:bg-interactive/20"
          title={`Expand ${hiddenCount} connection${hiddenCount === 1 ? "" : "s"}`}
        >
          <ChevronRight size={10} />
          +{hiddenCount > 99 ? "99+" : hiddenCount}
        </button>
      )}
      {canCollapse && (
        <button
          type="button"
          onClick={(e) => {
            e.stopPropagation();
            d.onCollapse?.();
          }}
          className="absolute -bottom-2 left-1/2 z-10 flex -translate-x-1/2 items-center gap-0.5 rounded-full border border-overlay-strong bg-surface-card px-2 py-0.5 text-[9px] font-semibold text-cx-muted shadow-elevation-1 transition-colors hover:text-cx-text"
          title="Collapse expanded connections"
        >
          <ChevronDown size={10} />
          Collapse
        </button>
      )}
      {d.dependency_count != null && d.dependency_count > 0 && (
        <span className="absolute -right-1.5 -top-1.5 flex h-5 min-w-[20px] items-center justify-center rounded-full border border-overlay-strong bg-overlay-muted px-1 text-[9px] font-bold text-cx-text">
          {d.dependency_count > 99 ? "99+" : d.dependency_count}
        </span>
      )}
      {isCriticalHealth(d.health) && (
        <span className="absolute -left-1 -top-1 flex h-4 w-4 items-center justify-center rounded-full bg-cx-danger/90 text-primary-on">
          <AlertTriangle size={9} />
        </span>
      )}
      {selected && <span className="graph-node-ripple pointer-events-none absolute inset-0 rounded-xl" />}
      <Handle type="source" position={Position.Bottom} className="!h-2 !w-2 !border-0 !bg-overlay-accent" />
    </motion.div>
  );
}

export const nodeTypes = { dependency: DependencyNode, cluster: DependencyNode };
