import { cn } from "@/lib/utils";
import { useGraphStore } from "@/stores/graphStore";

import { LEGEND_ITEMS } from "../edges/edgeTheme";

export function GraphLegend({ className }: { className?: string }) {
  const showLegend = useGraphStore((s) => s.showLegend);
  if (!showLegend) return null;

  return (
    <div
      className={cn(
        "graph-legend glass-panel absolute top-4 right-4 z-10 rounded-xl p-3 shadow-elevation-2",
        className,
      )}
    >
      <div className="mb-2 text-[10px] font-semibold uppercase tracking-wider text-cx-text">Legend</div>
      {LEGEND_ITEMS.map(({ key, color }) => (
        <div key={key} className="flex items-center gap-2 py-0.5 text-[10px] text-cx-muted">
          <span className="h-0.5 w-5 rounded-full" style={{ background: color }} />
          {key}
        </div>
      ))}
    </div>
  );
}
