import { useCallback, useEffect, useRef, useState } from "react";

import { Terminal } from "xterm";
import "xterm/css/xterm.css";

import { api } from "@/api/client";
import { ShellPanels } from "@/design-system/ShellPanels";
import { AICard } from "@/design-system/AICard";
import { StatusChip } from "@/design-system/StatusChip";
import { BottomPanelTabs } from "@/shell/BottomPanel";
import { useWorkspaceStore } from "@/stores/workspaceStore";
import { Card } from "@/design-system/Card";
import { SectionLabel } from "@/design-system/SectionLabel";
import { showToast } from "@/lib/toast";
import { TerminalDebugOverlay } from "./TerminalDebugOverlay";

const PF_KEYS = ["PF3", "PF15", "PF1", "PF7", "PF8", "PF12"] as const;
const TN3270_ROWS = 24;
const TN3270_COLS = 80;
const HOST_POLL_MS = 100;
const HOST_WAIT_MS = 120_000;
const AID_DEBOUNCE_MS = 600;

function isIspfInputErrorScreen(text: string): boolean {
  const upper = text.toUpperCase();
  return upper.includes("UNIDENTIFIED INPUT FIELD") || upper.includes("INPUT NOT RECOGNIZED");
}

function isIspfOptionMenu(text: string): boolean {
  const upper = text.toUpperCase();
  return upper.includes("ISPF PRIMARY OPTION MENU") || (upper.includes("OPTION") && upper.includes("===>") && upper.includes("ISP@PRIM"));
}

function isLoopingErrorScreen(text: string): boolean {
  const upper = text.toUpperCase();
  return upper.includes("IF LOOPING") || upper.includes("IKTXLOG") || upper.includes("TGET RC=");
}

type TerminalScreen = {
  text?: string[];
  ansi?: string[];
  cursor_row?: number;
  cursor_col?: number;
  keyboard_locked?: boolean;
  can_accept_input?: boolean;
};

type TerminalScreenResponse = TerminalScreen & Record<string, unknown>;

function normalizeScreen(raw: TerminalScreenResponse): TerminalScreen {
  const text = Array.isArray(raw.text) ? raw.text.map(String) : undefined;
  const ansi = Array.isArray(raw.ansi) ? raw.ansi.map(String) : undefined;
  return {
    text,
    ansi,
    cursor_row: typeof raw.cursor_row === "number" ? raw.cursor_row : 1,
    cursor_col: typeof raw.cursor_col === "number" ? raw.cursor_col : 1,
    keyboard_locked: Boolean(raw.keyboard_locked),
    can_accept_input: raw.can_accept_input !== false,
  };
}

function sleep(ms: number) {
  return new Promise<void>((resolve) => setTimeout(resolve, ms));
}

/** Strip SGR sequences to count visible 3270 columns. */
function visibleCols(line: string): number {
  return line.replace(/\x1b\[[0-9;]*m/g, "").length;
}

/** Paint the full 24×80 3270 buffer into xterm (fixed geometry — not line-scroll). */
function renderScreen(term: Terminal, screen: TerminalScreen) {
  if (term.rows !== TN3270_ROWS || term.cols !== TN3270_COLS) {
    term.resize(TN3270_COLS, TN3270_ROWS);
  }

  const ansiLines = screen.ansi;
  const textLines = screen.text ?? [];
  const useAnsi = Boolean(ansiLines?.length);

  let buf = "\x1b[2J\x1b[H";
  for (let row = 0; row < TN3270_ROWS; row++) {
    if (useAnsi) {
      let line = ansiLines![row] ?? "";
      const missing = TN3270_COLS - visibleCols(line);
      if (missing > 0) {
        const reset = "\x1b[0m";
        const resetAt = line.lastIndexOf(reset);
        const pad = " ".repeat(missing);
        line = resetAt >= 0 ? `${line.slice(0, resetAt)}${pad}${line.slice(resetAt)}` : `${line}${pad}`;
      }
      buf += line;
    } else {
      const line = (textLines[row] ?? "").padEnd(TN3270_COLS, " ").slice(0, TN3270_COLS);
      buf += line;
    }
    if (row < TN3270_ROWS - 1) {
      buf += "\r\n";
    }
  }
  const crow = screen.cursor_row ?? 1;
  const ccol = screen.cursor_col ?? 1;
  buf += `\x1b[${crow};${ccol}H`;
  term.write(buf);
}

/** Map PC function keys to TN3270 PF keys (F1–F12 → PF1–PF12, Shift+F1–F12 → PF13–PF24). */
function mapFunctionKeyToPf(key: string, shiftKey: boolean): { token: string; label: string } | null {
  const match = /^F(\d{1,2})$/i.exec(key);
  if (!match) return null;
  const fn = Number.parseInt(match[1], 10);
  if (fn < 1 || fn > 12) return null;
  const pf = shiftKey ? fn + 12 : fn;
  return {
    token: `[PF${pf}]`,
    label: shiftKey ? `Shift+${key.toUpperCase()} (PF${pf})` : `${key.toUpperCase()} (PF${pf})`,
  };
}

function mapKeyToInput(key: string, shiftKey: boolean): { token: string; aid: boolean; label?: string } | null {
  const pf = mapFunctionKeyToPf(key, shiftKey);
  if (pf) {
    return { token: pf.token, aid: true, label: pf.label };
  }

  switch (key) {
    case "Enter":
      return { token: "[ENTER]", aid: true };
    case "Backspace":
      return { token: "\x08", aid: false };
    case "Tab":
      return { token: shiftKey ? "[BACKTAB]" : "\t", aid: false };
    case "ArrowLeft":
      return { token: "[LEFT]", aid: false };
    case "ArrowRight":
      return { token: "[RIGHT]", aid: false };
    case "ArrowUp":
      return { token: "[UP]", aid: false };
    case "ArrowDown":
      return { token: "[DOWN]", aid: false };
    default:
      return null;
  }
}

type FieldEdit = { row: number; col: number; value: string };

export function TerminalWorkspace() {
  const containerRef = useRef<HTMLDivElement>(null);
  const termRef = useRef<Terminal | null>(null);
  const aidInFlightRef = useRef(false);
  const lastAidAtRef = useRef(0);
  const focusedRef = useRef(false);
  const fieldEditRef = useRef<FieldEdit | null>(null);
  const screenCursorRef = useRef({ row: 1, col: 1 });
  const [sessionHistory, setSessionHistory] = useState<string[]>([]);
  const [status, setStatus] = useState<{ connected: boolean; host: string; user: string; port?: number } | null>(null);
  const [screenCapture, setScreenCapture] = useState("");
  const [screenDebug, setScreenDebug] = useState("");
  const [focused, setFocused] = useState(false);
  const [waitingForHost, setWaitingForHost] = useState(false);
  const [debugOverlay, setDebugOverlay] = useState(false);
  const bottomTab = useWorkspaceStore((s) => s.bottomPanelTab);
  const setBottomTab = useWorkspaceStore((s) => s.setBottomPanelTab);

  const applyScreen = useCallback((term: Terminal, raw: TerminalScreenResponse) => {
    const screen = normalizeScreen(raw);
    renderScreen(term, screen);
    const text = (screen.text ?? []).join("\n");
    setScreenCapture(text);
    screenCursorRef.current = {
      row: screen.cursor_row ?? 1,
      col: screen.cursor_col ?? 1,
    };
    const debug = (raw as { debug?: { last_aid_hex?: string; last_inbound_hex?: string; modified_fields?: unknown; cursor_addr?: number } }).debug;
    if (debug?.last_aid_hex) {
      const summary = [
        `AID → ${debug.last_aid_hex}`,
        debug.last_inbound_hex ? `HOST ← ${debug.last_inbound_hex}` : "",
        debug.cursor_addr != null ? `cursor_addr=${debug.cursor_addr}` : "",
        debug.modified_fields ? `mdt=${JSON.stringify(debug.modified_fields)}` : "",
      ].filter(Boolean).join("\n");
      setScreenDebug(summary);
      console.info("[TN3270 aid]", summary);
    }
    if (isIspfOptionMenu(text) && isIspfInputErrorScreen(text)) {
      showToast("ISPF input error — press PF3, then Tab to Option ===> and enter a menu number", "warning");
    }
  }, []);

  const localInputRef = useRef<(text: string) => Promise<void>>(async () => {});
  const sendAidRef = useRef<(text: string, label: string) => Promise<void>>(async () => {});

  const localInput = useCallback(async (text: string) => {
    const term = termRef.current;
    if (!term || aidInFlightRef.current) return;
    try {
      let payload = text;
      if (text.length === 1 && text >= " ") {
        const { row, col } = screenCursorRef.current;
        const edit = fieldEditRef.current;
        if (!edit || edit.row !== row || col < edit.col) {
          fieldEditRef.current = { row, col, value: text };
        } else {
          fieldEditRef.current = { ...edit, value: edit.value + text };
        }
        payload = `[eraseeof]${fieldEditRef.current.value}`;
      } else if (text === "\x08") {
        const edit = fieldEditRef.current;
        if (edit && edit.value.length > 0) {
          const next = edit.value.slice(0, -1);
          fieldEditRef.current = next.length > 0 ? { ...edit, value: next } : null;
          payload = next.length > 0 ? `[eraseeof]${next}` : "[eraseeof]";
        }
      } else if (text === "\t" || text === "[BACKTAB]") {
        fieldEditRef.current = null;
      }
      const screen = await api.terminalInput(payload);
      applyScreen(term, screen);
      if (screen.keyboard_locked) {
        showToast("Host is processing — wait before typing", "warning");
      } else if (text.length === 1 && text >= " " && screen.can_accept_input === false) {
        showToast("Click the Option ===> field (or press Tab), then type a menu number", "warning");
      }
    } catch (e) {
      showToast(e instanceof Error ? e.message : "Input failed", "error");
    }
  }, [applyScreen]);

  const sendAid = useCallback(async (text: string, label: string) => {
    const term = termRef.current;
    if (!term || aidInFlightRef.current) return;

    const now = Date.now();
    if (now - lastAidAtRef.current < AID_DEBOUNCE_MS) {
      return;
    }

    if (text === "[ENTER]" && isLoopingErrorScreen(screenCapture)) {
      showToast("This screen is in an error loop — press PF3 or PF15, not Enter", "warning");
      return;
    }

    lastAidAtRef.current = now;
    aidInFlightRef.current = true;
    setWaitingForHost(true);
    try {
      const edit = fieldEditRef.current;
      const cursor = screenCursorRef.current;
      let screen =
        edit && edit.value.length > 0
          ? await api.terminalSendFields(
              [{ row: edit.row, col: edit.col, value: edit.value }],
              text,
              cursor,
            )
          : await api.terminalAid(text);
      fieldEditRef.current = null;
      applyScreen(term, screen);

      const deadline = Date.now() + HOST_WAIT_MS;
      while (screen.keyboard_locked && Date.now() < deadline) {
        await sleep(HOST_POLL_MS);
        screen = await api.terminalScreen();
        applyScreen(term, screen);
      }

      if (screen.keyboard_locked) {
        showToast("Host response timed out", "error");
        const unlocked = await api.terminalScreen();
        applyScreen(term, unlocked);
      } else {
        const line = `[${new Date().toLocaleTimeString()}] → ${label}`;
        setSessionHistory((prev) => [...prev, line]);
      }
    } catch (e) {
      showToast(e instanceof Error ? e.message : "AID send failed", "error");
    } finally {
      aidInFlightRef.current = false;
      setWaitingForHost(false);
      term.focus();
    }
  }, [applyScreen, screenCapture]);

  localInputRef.current = localInput;
  sendAidRef.current = sendAid;

  const refreshScreen = useCallback(async () => {
    const term = termRef.current;
    if (!term || aidInFlightRef.current || focusedRef.current) return;
    try {
      const screen = await api.terminalScreen();
      applyScreen(term, screen);
    } catch (e) {
      term.writeln(`\r\n[screen error: ${e instanceof Error ? e.message : "unknown"}]`);
    }
  }, [applyScreen]);

  useEffect(() => {
    if (!status?.connected) return;
    const timer = setInterval(() => {
      void refreshScreen();
    }, 2000);
    return () => clearInterval(timer);
  }, [refreshScreen, status?.connected]);

  useEffect(() => {
    if (!containerRef.current) return;
    const container = containerRef.current;

    const term = new Terminal({
      rows: TN3270_ROWS,
      cols: TN3270_COLS,
      theme: {
        background: "#000000",
        foreground: "#33FFFF",
        cursor: "#33FFFF",
        selectionBackground: "#33FFFF33",
      },
      fontFamily: '"IBM Plex Mono", "Consolas", monospace',
      fontSize: 14,
      letterSpacing: 0,
      lineHeight: 1,
      cursorBlink: true,
      convertEol: true,
      scrollback: 0,
      windowsMode: true,
      disableStdin: false,
    });
    term.open(container);
    term.resize(TN3270_COLS, TN3270_ROWS);
    term.focus();
    termRef.current = term;

    const focusTerminal = () => {
      term.focus();
      focusedRef.current = true;
      setFocused(true);
    };

    const blurTerminal = () => {
      focusedRef.current = false;
      setFocused(false);
    };

    container.addEventListener("mousedown", focusTerminal);
    const onCellClick = (e: MouseEvent) => {
      focusTerminal();
      const rect = container.getBoundingClientRect();
      const cellW = rect.width / TN3270_COLS;
      const cellH = rect.height / TN3270_ROWS;
      const col = Math.min(TN3270_COLS, Math.max(1, Math.floor((e.clientX - rect.left) / cellW) + 1));
      const row = Math.min(TN3270_ROWS, Math.max(1, Math.floor((e.clientY - rect.top) / cellH) + 1));
      void api.terminalCursor(row, col).then((screen) => {
        fieldEditRef.current = null;
        if (termRef.current) applyScreen(termRef.current, screen);
      }).catch(() => {});
    };
    container.addEventListener("click", onCellClick);
    term.textarea?.addEventListener("focus", () => {
      focusedRef.current = true;
      setFocused(true);
    });
    term.textarea?.addEventListener("blur", blurTerminal);

    term.attachCustomKeyEventHandler((event) => {
      if (event.type !== "keydown") return true;

      if (event.ctrlKey && event.shiftKey && event.key.toLowerCase() === "d") {
        event.preventDefault();
        setDebugOverlay((v) => !v);
        return false;
      }

      const pfKey = mapFunctionKeyToPf(event.key, event.shiftKey);
      if (pfKey) {
        event.preventDefault();
        event.stopPropagation();
        void sendAidRef.current(pfKey.token, pfKey.label);
        return false;
      }

      if (event.ctrlKey || event.metaKey || event.altKey) return true;

      const mapped = mapKeyToInput(event.key, event.shiftKey);
      if (mapped) {
        event.preventDefault();
        event.stopPropagation();
        if (mapped.aid) {
          void sendAidRef.current(mapped.token, mapped.label ?? event.key);
        } else {
          void localInputRef.current(mapped.token);
        }
        return false;
      }

      if (event.key.length === 1 && event.key >= " ") {
        event.preventDefault();
        event.stopPropagation();
        void localInputRef.current(event.key);
        return false;
      }

      return true;
    });

    void (async () => {
      try {
        let st = await api.terminalStatus();
        if (!st.connected) {
          await api.terminalConnect("127.0.0.1", 3270, "HERC01", "CUL8TR");
          st = await api.terminalStatus();
        }
        setStatus({ connected: st.connected, host: st.host, port: st.port, user: st.user });
        setSessionHistory([`Session connected — ${st.host}:${st.port} as ${st.user}`]);
        try {
          await api.terminalLogon("HERC01", "CUL8TR");
          setSessionHistory((prev) => [...prev, "TSO logon complete (RECONNECT used if session was in use)"]);
        } catch (logonErr) {
          const msg = logonErr instanceof Error ? logonErr.message : "logon failed";
          setSessionHistory((prev) => [...prev, `Logon: ${msg}`]);
        }
        const screen = await api.terminalScreen();
        if (termRef.current === term) {
          applyScreen(term, screen);
        }
        focusTerminal();
      } catch (e) {
        setSessionHistory([`Connection failed: ${e instanceof Error ? e.message : "unknown"}`]);
      }
    })();

    return () => {
      container.removeEventListener("mousedown", focusTerminal);
      container.removeEventListener("click", onCellClick);
      term.dispose();
      if (termRef.current === term) {
        termRef.current = null;
      }
    };
  }, [applyScreen]);

  const left = (
    <div className="p-4 text-xs space-y-3">
      <h2 className="text-[11px] font-semibold uppercase tracking-wider text-cx-muted">Sessions</h2>
      <Card padding="sm" className="border-interactive/25 bg-interactive-muted">
        <div className="flex items-center justify-between">
          <span className="font-medium text-cx-text">{status?.host || "LPAR"}</span>
          <StatusChip status={status?.connected ? "connected" : "offline"} label={status?.connected ? "Active" : "Offline"} />
        </div>
        <p className="mt-1 font-mono text-[10px] text-cx-muted">
          TN3270 · {status?.user ?? "—"}
        </p>
        {!focused && (
          <p className="mt-2 text-[10px] text-cx-warning">Click the terminal panel to enable keyboard input.</p>
        )}
        {waitingForHost && (
          <p className="mt-2 text-[10px] text-cx-warning">Waiting for host response…</p>
        )}
      </Card>
    </div>
  );

  const center = (
    <div className="relative h-full p-3">
      <div className="absolute inset-3 overflow-auto rounded-xl border border-overlay shadow-elevation-3 bg-black">
        <div
          ref={containerRef}
          className="inline-block min-w-max cursor-text outline-none"
          style={{ minWidth: `${TN3270_COLS}ch`, height: `${TN3270_ROWS}lh` }}
          tabIndex={0}
          role="application"
          aria-label="TN3270 terminal"
        />
      </div>
      <TerminalDebugOverlay
        active={debugOverlay}
        onToggle={() => setDebugOverlay((v) => !v)}
        containerRef={containerRef}
      />
      {waitingForHost && (
        <div className="pointer-events-none absolute inset-3 flex items-end justify-center rounded-xl pb-16">
          <span className="rounded-lg bg-black/80 px-3 py-1 font-mono text-[10px] text-cx-warning">
            Waiting for host…
          </span>
        </div>
      )}
      <div className="pointer-events-auto absolute bottom-6 left-1/2 z-10 flex -translate-x-1/2 gap-1 rounded-xl border border-overlay-strong bg-surface-card/95 px-2 py-1.5 shadow-elevation-2 backdrop-blur-md">
        {PF_KEYS.map((k) => (
          <button
            key={k}
            type="button"
            disabled={waitingForHost}
            onClick={() => void sendAid(`[${k}]`, k)}
            className="rounded-lg px-3 py-1.5 font-mono text-[10px] font-medium text-cx-muted transition-all hover:bg-overlay-muted hover:text-cx-text disabled:opacity-40"
          >
            {k}
          </button>
        ))}
      </div>
    </div>
  );

  const right = (
    <div className="p-4 space-y-3">
      <SectionLabel>Terminal Assistant</SectionLabel>
      <AICard title="Navigation Help" confidence={87} tools={["terminal-sim"]}>
        Click the Option {"===>"} field (or press Tab), type a menu number (0–9), then Enter. Use F1–F12 for PF1–PF12 (Shift+F1–F12 for PF13–PF24). If you see UNIDENTIFIED INPUT FIELD, press PF3 first. For IKTXLOG / IF LOOPING, press PF3 or PF15 — not Enter.
      </AICard>
    </div>
  );

  const bottom = (
    <BottomPanelTabs tabs={[{ id: "history", label: "History" }, { id: "capture", label: "Screen Capture" }, { id: "debug", label: "TN3270 Debug" }]} active={bottomTab} onChange={setBottomTab}>
      {bottomTab === "history" && (
        <ul className="max-h-32 space-y-1 overflow-auto font-mono text-xs text-cx-muted">
          {sessionHistory.map((line, i) => (
            <li key={i}>{line}</li>
          ))}
        </ul>
      )}
      {bottomTab === "capture" && (
        <div className="max-h-32 space-y-2 overflow-auto">
          {screenDebug && (
            <pre className="whitespace-pre-wrap font-mono text-[10px] text-cx-warning">{screenDebug}</pre>
          )}
          <pre className="whitespace-pre-wrap font-mono text-[10px] text-cx-success/70">{screenCapture || "No screen data."}</pre>
        </div>
      )}
      {bottomTab === "debug" && (
        <div className="max-h-32 space-y-1 overflow-auto font-mono text-[10px] text-cx-muted">
          <p>Press <kbd className="rounded border border-overlay px-1">Ctrl+Shift+D</kbd> to toggle the field overlay.</p>
          <p>Green = writable fields · Red = protected · Yellow border = MDT set</p>
          <p>Click any cell in overlay mode to inspect buffer address, FA byte, and field boundaries.</p>
          <p>Use <code className="text-cx-warning">api.terminalDebug(&quot;validate&quot;)</code> before Enter to catch Read Modified issues.</p>
        </div>
      )}
    </BottomPanelTabs>
  );

  return <ShellPanels left={left} center={center} right={right} bottom={bottom} background="terminal" bottomOpen rightOpen />;
}
