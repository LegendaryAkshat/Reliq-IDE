import type { NodeProps } from "@xyflow/react";

import type { SwimlaneZoneData } from "./types";

export function SwimlaneZoneNode({ data }: NodeProps) {
  const d = data as SwimlaneZoneData;

  return (
    <div
      className="pointer-events-none relative h-full w-full rounded-sm border"
      style={{
        background: "var(--graph-zone-swimlane-bg)",
        borderColor: "var(--graph-zone-swimlane-border)",
      }}
    >
      <span
        className="absolute left-2 top-2 text-[10px] font-bold uppercase tracking-wider"
        style={{ color: "var(--graph-zone-swimlane-text)" }}
      >
        {d.label}
      </span>
    </div>
  );
}

export const swimlaneZoneNodeTypes = { swimlaneZone: SwimlaneZoneNode };
