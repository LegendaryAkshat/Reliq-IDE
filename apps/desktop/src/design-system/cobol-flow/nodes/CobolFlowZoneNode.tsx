import type { NodeProps } from "@xyflow/react";

import type { CobolFlowZoneData } from "../types";

export function CobolFlowZoneNode({ data }: NodeProps) {
  const d = data as CobolFlowZoneData;

  if (d.zoneKind === "columnSeparator") {
    return (
      <div className="pointer-events-none h-full w-full">
        <div className="mx-auto h-full w-px bg-overlay-muted" />
      </div>
    );
  }

  if (d.zoneKind === "resourceHeader") {
    return (
      <div className="pointer-events-none h-full w-full">
        <span className="inline-block rounded border border-overlay-strong bg-surface-card px-1.5 py-0.5 text-[9px] font-semibold uppercase tracking-wider text-cx-text shadow-elevation-1">
          {d.label}
        </span>
      </div>
    );
  }

  if (d.zoneKind === "sectionBand") {
    const label = d.label ?? "";
    const truncated = label.length > 22 ? `${label.slice(0, 20)}…` : label;
    return (
      <div className="pointer-events-none relative flex h-full w-full items-stretch justify-start">
        <div
          className="relative box-border flex h-full w-full max-w-full items-center justify-center overflow-hidden rounded-md border px-0.5 py-1 shadow-elevation-1"
          style={{
            background: "var(--graph-zone-section-bg)",
            borderColor: "var(--graph-zone-section-border)",
            boxShadow: "var(--graph-node-shadow)",
          }}
        >
          <span
            className="absolute left-0 top-1 bottom-1 w-0.5 rounded-full"
            style={{ background: "var(--graph-zone-section-accent)" }}
          />
          <span
            className="max-w-full truncate pl-2 text-[9px] font-semibold uppercase tracking-wide"
            style={{
              color: "var(--graph-zone-section-text)",
              writingMode: "vertical-rl",
              transform: "rotate(180deg)",
            }}
            title={label}
          >
            {truncated}
          </span>
        </div>
      </div>
    );
  }

  if (d.zoneKind === "copyPanel") {
    return (
      <div
        className="pointer-events-none relative h-full w-full rounded-lg border border-dashed"
        style={{
          background: "var(--graph-zone-copy-bg)",
          borderColor: "var(--graph-zone-copy-border)",
        }}
      >
        <span
          className="absolute left-1/2 top-1 -translate-x-1/2 rounded border px-1.5 py-0.5 text-[9px] font-semibold uppercase tracking-wider shadow-elevation-1"
          style={{
            background: "var(--graph-zone-copy-bg)",
            borderColor: "var(--graph-zone-copy-border)",
            color: "var(--graph-zone-copy-text)",
          }}
        >
          {d.label ?? "Copybooks"}
        </span>
      </div>
    );
  }

  return (
    <div
      className="pointer-events-none relative h-full w-full rounded-lg border"
      style={{
        background: "var(--graph-zone-procedure-bg)",
        borderColor: "var(--graph-zone-procedure-border)",
      }}
    >
      <span
        className="absolute left-2 top-1 rounded border px-1.5 py-0.5 text-[9px] font-semibold uppercase tracking-wider shadow-elevation-1"
        style={{
          background: "var(--graph-zone-procedure-bg)",
          borderColor: "var(--graph-zone-procedure-border)",
          color: "var(--graph-zone-procedure-text)",
        }}
      >
        {d.label ?? "Procedure Division"}
      </span>
    </div>
  );
}

export const cobolZoneNodeTypes = { cobolZone: CobolFlowZoneNode };
