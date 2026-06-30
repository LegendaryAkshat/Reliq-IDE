import { cn } from "@/lib/utils";
import type { DepthPreset } from "@/stores/graphStore";
import { useGraphStore } from "@/stores/graphStore";

const PRESETS: { value: DepthPreset; label: string; desc: string }[] = [
  { value: 1, label: "1", desc: "Immediate" },
  { value: 2, label: "2", desc: "Related" },
  { value: 3, label: "3", desc: "Extended" },
  { value: 4, label: "4", desc: "System" },
  { value: 0, label: "∞", desc: "Entire App" },
];

interface GraphDepthControlProps {
  value: DepthPreset;
  onChange: (depth: DepthPreset) => void;
  className?: string;
}

export function GraphDepthControl({ value, onChange, className }: GraphDepthControlProps) {
  const setDepthPreset = useGraphStore((s) => s.setDepthPreset);

  return (
    <div className={cn("flex items-center gap-1", className)}>
      {PRESETS.map((p) => (
        <button
          key={p.value}
          type="button"
          title={p.desc}
          onClick={() => {
            setDepthPreset(p.value);
            onChange(p.value);
          }}
          className={cn(
            "flex flex-col items-center rounded-lg px-2 py-1 transition-all",
            value === p.value
              ? "bg-overlay-muted text-cx-text ring-1 ring-interactive/30"
              : "text-cx-muted hover:bg-overlay-subtle hover:text-cx-text",
          )}
        >
          <span className="text-xs font-bold">{p.label}</span>
          <span className="text-[8px] uppercase tracking-wide opacity-70">{p.desc}</span>
        </button>
      ))}
    </div>
  );
}

export function depthPresetToApi(depth: DepthPreset): number {
  return depth === 0 ? 0 : depth;
}
