import { getJclEdgeLegendColors } from "./jclFlowTheme";

export function JclFlowLegend() {
  const items = getJclEdgeLegendColors();

  return (
    <div className="glass-panel absolute bottom-3 left-3 z-10 flex flex-wrap items-center gap-3 rounded-xl px-3 py-2 text-[10px] shadow-elevation-2">
      {items.map((item) => (
        <span key={item.key} className="flex items-center gap-1.5 text-cx-muted">
          <span className="inline-block h-0.5 w-5 rounded" style={{ background: item.color }} />
          {item.key}
        </span>
      ))}
    </div>
  );
}
