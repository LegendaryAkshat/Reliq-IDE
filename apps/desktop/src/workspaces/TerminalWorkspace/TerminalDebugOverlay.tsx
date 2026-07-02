import { useCallback, useEffect, useState } from "react";

import { api } from "@/api/client";

const TN3270_ROWS = 24;
const TN3270_COLS = 80;

type DecodedField = {
  start_addr: number;
  end_addr: number;
  length: number;
  protected: boolean;
  numeric: boolean;
  hidden: boolean;
  modified: boolean;
  color: string;
  highlight: string;
  text: string;
  start_row: number;
  start_col: number;
};

type CursorInfo = {
  row: number;
  col: number;
  addr: number;
  in_field: boolean;
  field_start?: number;
  field_end?: number;
  protected: boolean;
  editable: boolean;
  current_char: string;
};

type CellInfo = {
  addr: number;
  row: number;
  col: number;
  char: string;
  is_field_attribute: boolean;
  fa_byte: string;
  protected: boolean;
  mdt: boolean;
  field?: DecodedField;
};

type DbgEvent = {
  seq: number;
  timestamp: string;
  kind: string;
  summary: string;
  detail?: unknown;
};

type DebugState = {
  enabled: boolean;
  fields: DecodedField[];
  cursor: CursorInfo | null;
  events: DbgEvent[];
  validation: { valid: boolean; issues: Array<{ severity: string; code: string; message: string }> } | null;
};

type Props = {
  active: boolean;
  onToggle: () => void;
  containerRef: React.RefObject<HTMLDivElement | null>;
};

export function TerminalDebugOverlay({ active, onToggle, containerRef }: Props) {
  const [debug, setDebug] = useState<DebugState>({
    enabled: false,
    fields: [],
    cursor: null,
    events: [],
    validation: null,
  });
  const [cellInfo, setCellInfo] = useState<CellInfo | null>(null);
  const [recording, setRecording] = useState(false);

  const refresh = useCallback(async () => {
    if (!active) return;
    try {
      const status = await api.terminalDebug("status");
      if (!status.enabled) {
        await api.terminalDebug("enable");
      }
      const [screen, cursor, logs, validation] = await Promise.all([
        api.terminalDebug("screen"),
        api.terminalDebug("cursor"),
        api.terminalDebug("logs", { limit: 50 }),
        api.terminalDebug("validate", { aid: 0x7d }),
      ]);
      const fields = (screen as { fields?: DecodedField[] }).fields ?? [];
      const events = (logs as { events?: DbgEvent[] }).events ?? [];
      setDebug({
        enabled: true,
        fields,
        cursor: cursor as CursorInfo,
        events,
        validation: validation as DebugState["validation"],
      });
    } catch {
      /* debug API unavailable */
    }
  }, [active]);

  useEffect(() => {
    if (!active) return;
    void refresh();
    const timer = setInterval(() => void refresh(), 1500);
    return () => clearInterval(timer);
  }, [active, refresh]);

  const onOverlayClick = useCallback(
    (e: React.MouseEvent<HTMLDivElement>) => {
      if (!active || !containerRef.current) return;
      e.stopPropagation();
      const rect = containerRef.current.getBoundingClientRect();
      const cellW = rect.width / TN3270_COLS;
      const cellH = rect.height / TN3270_ROWS;
      const col = Math.min(TN3270_COLS, Math.max(1, Math.floor((e.clientX - rect.left) / cellW) + 1));
      const row = Math.min(TN3270_ROWS, Math.max(1, Math.floor((e.clientY - rect.top) / cellH) + 1));
      void api.terminalDebug("cell", { row, col }).then((info) => {
        setCellInfo(info as CellInfo);
      }).catch(() => {});
    },
    [active, containerRef],
  );

  const toggleRecording = useCallback(async () => {
    if (recording) {
      await api.terminalDebug("replay/stop");
      await api.terminalDebug("replay/export", { name: `session-${Date.now()}.tnr` });
      setRecording(false);
    } else {
      await api.terminalDebug("replay/start");
      setRecording(true);
    }
  }, [recording]);

  if (!active) {
    return (
      <button
        type="button"
        onClick={onToggle}
        className="absolute right-4 top-4 z-20 rounded-lg border border-cx-warning/40 bg-black/80 px-2 py-1 font-mono text-[9px] text-cx-warning hover:bg-cx-warning/10"
        title="Toggle TN3270 debug overlay (Ctrl+Shift+D)"
      >
        DBG
      </button>
    );
  }

  return (
    <>
      {/* Field boundary overlay */}
      <div
        className="pointer-events-auto absolute inset-3 z-10 cursor-crosshair"
        onClick={onOverlayClick}
        aria-hidden
      >
        <svg className="h-full w-full" viewBox={`0 0 ${TN3270_COLS} ${TN3270_ROWS}`} preserveAspectRatio="none">
          {debug.fields.map((f) => {
            const x = f.start_col - 1;
            const y = f.start_row - 1;
            const w = Math.max(1, f.end_addr - f.start_addr);
            const fill = f.protected ? "rgba(255,80,80,0.12)" : "rgba(80,255,120,0.12)";
            const stroke = f.modified ? "#ffcc00" : f.protected ? "#ff5050" : "#50ff80";
            return (
              <rect
                key={f.start_addr}
                x={x}
                y={y}
                width={w}
                height={1}
                fill={fill}
                stroke={stroke}
                strokeWidth={0.04}
                vectorEffect="non-scaling-stroke"
              />
            );
          })}
          {debug.cursor && (
            <rect
              x={debug.cursor.col - 1}
              y={debug.cursor.row - 1}
              width={1}
              height={1}
              fill="none"
              stroke="#33ffff"
              strokeWidth={0.08}
              vectorEffect="non-scaling-stroke"
            />
          )}
        </svg>
      </div>

      {/* Debug control panel */}
      <div className="absolute left-4 top-4 z-20 max-h-[calc(100%-2rem)] w-72 overflow-auto rounded-xl border border-cx-warning/30 bg-black/90 p-3 font-mono text-[9px] text-cx-muted shadow-elevation-3">
        <div className="mb-2 flex items-center justify-between">
          <span className="font-semibold text-cx-warning">TN3270 Debug</span>
          <button type="button" onClick={onToggle} className="text-cx-muted hover:text-cx-text">
            ✕
          </button>
        </div>

        {debug.cursor && (
          <div className="mb-2 space-y-0.5 border-b border-overlay pb-2">
            <div className="text-cx-text">
              Cursor R{debug.cursor.row} C{debug.cursor.col} @addr {debug.cursor.addr}
            </div>
            <div>
              Field {debug.cursor.field_start ?? "—"}..{debug.cursor.field_end ?? "—"}{" "}
              {debug.cursor.protected ? "PROT" : "EDIT"} {debug.cursor.editable ? "✓" : "✗"}
            </div>
          </div>
        )}

        {cellInfo && (
          <div className="mb-2 space-y-0.5 border-b border-overlay pb-2 text-cx-success">
            <div>
              Cell R{cellInfo.row} C{cellInfo.col} addr={cellInfo.addr}
            </div>
            <div>
              &apos;{cellInfo.char}&apos; MDT={cellInfo.mdt ? "1" : "0"} {cellInfo.protected ? "PROT" : "UNPROT"}
            </div>
            {cellInfo.field && (
              <div>
                Field {cellInfo.field.start_addr}..{cellInfo.field.end_addr} len={cellInfo.field.length}
              </div>
            )}
          </div>
        )}

        {debug.validation && !debug.validation.valid && (
          <div className="mb-2 border-b border-overlay pb-2 text-cx-warning">
            <div className="font-semibold">Validation warnings</div>
            {debug.validation.issues.map((i) => (
              <div key={i.code}>
                [{i.severity}] {i.message}
              </div>
            ))}
          </div>
        )}

        <div className="mb-2 flex gap-1">
          <button
            type="button"
            onClick={() => void refresh()}
            className="rounded border border-overlay px-1.5 py-0.5 hover:bg-overlay-muted"
          >
            Refresh
          </button>
          <button
            type="button"
            onClick={() => void toggleRecording()}
            className={`rounded border px-1.5 py-0.5 ${recording ? "border-cx-warning text-cx-warning" : "border-overlay hover:bg-overlay-muted"}`}
          >
            {recording ? "Stop Rec" : "Record"}
          </button>
          <button
            type="button"
            onClick={() => void api.terminalDebug("validate", { aid: 0x7d }).then((v) => setDebug((d) => ({ ...d, validation: v as DebugState["validation"] })))}
            className="rounded border border-overlay px-1.5 py-0.5 hover:bg-overlay-muted"
          >
            Validate
          </button>
        </div>

        <div className="text-[8px]">
          <div className="mb-1 font-semibold text-cx-text">Events ({debug.events.length})</div>
          <div className="max-h-40 space-y-0.5 overflow-auto">
            {[...debug.events].reverse().map((ev) => (
              <div key={ev.seq} className="truncate">
                <span className="text-cx-warning">{ev.kind}</span> {ev.summary}
              </div>
            ))}
          </div>
        </div>

        <div className="mt-2 text-[8px] text-cx-muted">
          <span className="inline-block h-2 w-2 rounded-sm bg-red-500/30 ring-1 ring-red-500" /> Protected{" "}
          <span className="inline-block h-2 w-2 rounded-sm bg-green-500/30 ring-1 ring-green-500" /> Writable{" "}
          <span className="inline-block h-2 w-2 rounded-sm ring-1 ring-yellow-400" /> MDT
        </div>
      </div>
    </>
  );
}
