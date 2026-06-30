import { cn } from "@/lib/utils";
import { useGraphStore } from "@/stores/graphStore";
import { useSettingsStore } from "@/stores/settingsStore";

import { getLegendItems } from "../edges/edgeTheme";
import { getNodeTheme } from "../nodes/nodeTheme";

const NODE_KIND_LEGEND = [
  { kind: "program", label: "Program" },
  { kind: "copybook", label: "Copybook" },
  { kind: "table", label: "DB2 Table" },
  { kind: "jcl_job", label: "JCL Job" },
  { kind: "cics_transaction", label: "CICS" },
  { kind: "file", label: "Dataset" },
] as const;

export function GraphLegend({ className }: { className?: string }) {
  const showLegend = useGraphStore((s) => s.showLegend);
  const theme = useSettingsStore((s) => s.theme);
  if (!showLegend) return null;

  const edgeLegend = getLegendItems();

  return (
    <div
      className={cn(
        "graph-legend glass-panel absolute top-4 right-4 z-10 max-w-[200px] rounded-xl p-3 shadow-elevation-2",
        className,
      )}
      key={theme}
    >
      <div className="mb-2 text-[10px] font-semibold uppercase tracking-wider text-cx-text">Node types</div>
      <div className="mb-3 grid grid-cols-2 gap-x-2 gap-y-1">
        {NODE_KIND_LEGEND.map(({ kind, label }) => {
          const nodeTheme = getNodeTheme(kind);
          return (
            <div key={kind} className="flex items-center gap-1.5 text-[9px] text-cx-muted">
              <span className="h-2 w-2 shrink-0 rounded-sm" style={{ background: nodeTheme.accent }} />
              {label}
            </div>
          );
        })}
      </div>
      <div className="mb-1.5 text-[10px] font-semibold uppercase tracking-wider text-cx-text">Relationships</div>
      {edgeLegend.map(({ key, color }) => (
        <div key={key} className="flex items-center gap-2 py-0.5 text-[10px] text-cx-muted">
          <span className="h-0.5 w-5 rounded-full" style={{ background: color }} />
          {key}
        </div>
      ))}
    </div>
  );
}
