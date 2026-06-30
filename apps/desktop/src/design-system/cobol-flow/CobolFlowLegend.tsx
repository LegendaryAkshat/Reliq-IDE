import { getCobolNodeLegendColors, COBOL_EDGE_LEGEND } from "./cobolFlowTheme";
import { readCssVar } from "@/lib/graphTheme";
import { useSettingsStore } from "@/stores/settingsStore";

export function CobolFlowLegend() {
  const theme = useSettingsStore((s) => s.theme);
  const nodeLegend = getCobolNodeLegendColors();

  return (
    <div className="glass-panel absolute bottom-3 left-3 z-10 max-w-[180px] rounded-xl p-3 shadow-elevation-2" key={theme}>
      <div className="mb-2 text-[10px] font-semibold uppercase tracking-wider text-cx-text">Node types</div>
      <div className="mb-3 grid grid-cols-2 gap-x-2 gap-y-1">
        {nodeLegend.map(({ key, color }) => (
          <div key={key} className="flex items-center gap-1.5 text-[9px] text-cx-muted">
            <span className="h-2 w-2 shrink-0 rounded-sm" style={{ background: color }} />
            {key}
          </div>
        ))}
      </div>
      <div className="mb-1.5 text-[10px] font-semibold uppercase tracking-wider text-cx-text">Edges</div>
      <div className="space-y-1">
        {COBOL_EDGE_LEGEND.map(({ key, colorVar, dashed }) => (
          <div key={key} className="flex items-center gap-2 text-[9px] text-cx-muted">
            <span
              className="h-0 w-5 shrink-0 border-t-2"
              style={{ borderColor: readCssVar(colorVar), borderStyle: dashed ? "dashed" : "solid" }}
            />
            {key}
          </div>
        ))}
      </div>
    </div>
  );
}
