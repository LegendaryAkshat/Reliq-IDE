import type { NodeProps } from "@xyflow/react";

import type { JclFlowZoneData } from "../types";

export function JclFlowZoneNode({ data }: NodeProps) {
  const d = data as JclFlowZoneData;

  if (d.zoneKind === "procGroupBox") {
    return (
      <div
        className="pointer-events-none h-full w-full rounded-lg border-2 border-dashed"
        style={{
          borderColor: "color-mix(in srgb, var(--graph-accent-proc) 35%, transparent)",
          background: "color-mix(in srgb, var(--graph-accent-proc) 12%, var(--graph-node-fill))",
        }}
      />
    );
  }

  return (
    <div
      className="pointer-events-none h-full w-full border-b border-t"
      style={{
        background: "var(--graph-zone-swimlane-bg)",
        borderColor: "var(--graph-zone-swimlane-border)",
      }}
    />
  );
}

export const jclZoneNodeTypes = { jclZone: JclFlowZoneNode };
