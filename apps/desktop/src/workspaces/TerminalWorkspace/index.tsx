import { useCallback, useEffect, useRef, useState } from "react";
import { Plus, RefreshCw } from "lucide-react";

import { Terminal } from "xterm";
import "xterm/css/xterm.css";

import { api } from "@/api/client";
import { ShellPanels } from "@/design-system/ShellPanels";
import { AICard } from "@/design-system/AICard";
import { StatusChip } from "@/design-system/StatusChip";
import { BottomPanelTabs } from "@/shell/BottomPanel";
import { useWorkspaceStore } from "@/stores/workspaceStore";
import { Card } from "@/design-system/Card";
import { Button } from "@/design-system/Button";
import { SectionLabel } from "@/design-system/SectionLabel";
import { showToast } from "@/lib/toast";
import { cn } from "@/lib/utils";

const PF_KEYS = ["PF3", "PF15", "PF1", "PF7", "PF8", "PF12"] as const;
const TN3270_ROWS = 24;
const TN3270_COLS = 80;
const HOST_POLL_MS = 100;
const HOST_WAIT_MS = 120_000;
const AID_DEBOUNCE_MS = 600;
const DEFAULT_HOST = "127.0.0.1";
const DEFAULT_PORT = 3270;
const DEFAULT_USER = "HERC01";
const DEFAULT_PASSWORD = "CUL8TR";

function isIspfInputErrorScreen(text: string): boolean {
  const upper = text.toUpperCase();
  return upper.includes("UNIDENTIFIED INPUT FIELD") || upper.includes("INPUT NOT RECOGNIZED");
}

function isIspfOptionMenu(text: string): boolean {
  const upper = text.toUpperCase();
  return upper.includes("ISPF PRIMARY OPTION MENU") || (upper.includes("OPTION") && upper.includes("===>") && upper.includes("ISP@PRIM"));
}

function isTkBootBanner(text: string): boolean {
  const upper = text.toUpperCase();
  return (
    (upper.includes("TUR(N)KEY") ||
      upper.includes("MVS 3.8") ||
      upper.includes("HERCULES VERSION") ||
      (upper.includes("TK5") && upper.includes("CREDITS"))) &&
    !upper.includes("LOGON ===>") &&
    !upper.includes("ENTER LOGON OR LOGOFF")
  );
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

function historyTimestamp(): string {
  return new Date().toLocaleTimeString();
}

/** Automation-friendly history line for AID / control keys. */
function formatAidHistory(token: string, source?: string): string {
  const normalized = token.trim().toUpperCase();
  const aid = normalized.startsWith("[") ? normalized : `[${normalized}]`;
  const suffix = source ? ` // ${source}` : "";
  return `[${historyTimestamp()}] SEND ${aid}${suffix}`;
}

/** Automation-friendly history line for local character / control input. */
function formatInputHistory(token: string): string {
  const controlMap: Record<string, string> = {
    "\x08": "[BACKSPACE]",
    "\t": "[TAB]",
    "[BACKTAB]": "[BACKTAB]",
    "[LEFT]": "[LEFT]",
    "[RIGHT]": "[RIGHT]",
    "[UP]": "[UP]",
    "[DOWN]": "[DOWN]",
  };
  const mapped = controlMap[token] ?? token;
  if (mapped.startsWith("[")) {
    return `[${historyTimestamp()}] SEND ${mapped}`;
  }
  return `[${historyTimestamp()}] INPUT ${JSON.stringify(mapped)}`;
}

export function TerminalWorkspace() {
  const containerRef = useRef<HTMLDivElement>(null);
  const termRef = useRef<Terminal | null>(null);
  const aidInFlightRef = useRef(false);
  const lastAidAtRef = useRef(0);
  const focusedRef = useRef(false);
  const fieldEditRef = useRef<FieldEdit | null>(null);
  const screenCursorRef = useRef({ row: 1, col: 1 });
  const screenTextRef = useRef("");
  const connectionRef = useRef({
    host: DEFAULT_HOST,
    port: DEFAULT_PORT,
    user: DEFAULT_USER,
    password: DEFAULT_PASSWORD,
  });
  const [sessionHistory, setSessionHistory] = useState<string[]>([]);
  const [status, setStatus] = useState<{ connected: boolean; host: string; user: string; port?: number } | null>(null);
  const [screenCapture, setScreenCapture] = useState("");
  const [focused, setFocused] = useState(false);
  const [waitingForHost, setWaitingForHost] = useState(false);
  const [sessionAction, setSessionAction] = useState<"reconnect" | "new" | null>(null);
  const bottomTab = useWorkspaceStore((s) => s.bottomPanelTab);
  const setBottomTab = useWorkspaceStore((s) => s.setBottomPanelTab);

  const appendHistory = useCallback((line: string) => {
    setSessionHistory((prev) => [...prev, line]);
  }, []);

  useEffect(() => {
    setBottomTab("history");
  }, [setBottomTab]);

  const applyScreen = useCallback((term: Terminal, raw: TerminalScreenResponse) => {
    const screen = normalizeScreen(raw);
    renderScreen(term, screen);
    const text = (screen.text ?? []).join("\n");
    screenTextRef.current = text;
    setScreenCapture(text);
    screenCursorRef.current = {
      row: screen.cursor_row ?? 1,
      col: screen.cursor_col ?? 1,
    };
    if (isIspfOptionMenu(text) && isIspfInputErrorScreen(text)) {
      showToast("ISPF input error — press PF3, then Tab to Option ===> and enter a menu number", "warning");
    }
  }, []);

  const localInputRef = useRef<(text: string) => Promise<void>>(async () => {});
  const sendAidRef = useRef<(text: string, label: string) => Promise<void>>(async () => {});

  const localInput = useCallback(async (text: string) => {
    const term = termRef.current;
    if (!term || aidInFlightRef.current) return;
    appendHistory(formatInputHistory(text));
    try {
      // For TN3270/lib3270: just send the character or control token directly.
      // lib3270 handles cursor advancement internally.
      // Backspace = move cursor left (lib3270 does not have a "delete char" in place).
      const screen = await api.terminalInput(text);
      applyScreen(term, screen);
      if (screen.keyboard_locked) {
        showToast("Keyboard locked — host is processing", "warning");
      }
    } catch (e) {
      showToast(e instanceof Error ? e.message : "Input failed", "error");
    }
  }, [applyScreen, appendHistory]);

  const sendAid = useCallback(async (text: string, label: string) => {
    const term = termRef.current;
    if (!term || aidInFlightRef.current) return;

    const now = Date.now();
    if (now - lastAidAtRef.current < AID_DEBOUNCE_MS) {
      return;
    }

    lastAidAtRef.current = now;
    aidInFlightRef.current = true;
    setWaitingForHost(true);
    appendHistory(formatAidHistory(text, label));
    try {
      const beforeText = screenTextRef.current;
      const wasBootBanner = isTkBootBanner(beforeText);
      // Send the AID key directly — lib3270 already has the typed chars in its buffer
      let screen = await api.terminalAid(text);
      applyScreen(term, screen);

      // Poll until host unlocks keyboard, screen changes, or timeout
      const deadline = Date.now() + HOST_WAIT_MS;
      while (screen.keyboard_locked && Date.now() < deadline) {
        await sleep(HOST_POLL_MS);
        screen = await api.terminalScreen();
        applyScreen(term, screen);
        const joined = (screen.text ?? []).join("\n");
        if (joined.includes("***")) {
          break;
        }
        if (joined !== beforeText) {
          break;
        }
        if (wasBootBanner && !isTkBootBanner(joined)) {
          break;
        }
      }

      if (screen.keyboard_locked) {
        showToast("Host response timed out", "error");
        const unlocked = await api.terminalScreen();
        applyScreen(term, unlocked);
      }
    } catch (e) {
      showToast(e instanceof Error ? e.message : "AID send failed", "error");
    } finally {
      aidInFlightRef.current = false;
      setWaitingForHost(false);
      term.focus();
    }
  }, [applyScreen, appendHistory]);

  localInputRef.current = localInput;
  sendAidRef.current = sendAid;

  const runLogon = useCallback(
    async (user: string, password: string) => {
      const term = termRef.current;
      if (!term) return;
      appendHistory(`[${historyTimestamp()}] LOGON ${user} (automated)`);
      const screen = await api.terminalLogon(user, password);
      applyScreen(term, screen);
      const joined = (screen.text ?? []).join("\n").toUpperCase();
      if (joined.includes("READY") || joined.includes("SESSION ESTABLISHED") || joined.includes("***")) {
        appendHistory(`[${historyTimestamp()}] LOGON complete → READY`);
      }
    },
    [appendHistory, applyScreen],
  );

  const syncSession = useCallback(
    async (label: string) => {
      const term = termRef.current;
      if (!term) return;

      const { host, port, user, password } = connectionRef.current;
      await api.terminalConnect(host, port, user, password);
      const st = await api.terminalStatus();
      connectionRef.current = {
        host: st.host || host,
        port: st.port || port,
        user: st.user || user,
        password,
      };
      setStatus({
        connected: st.connected,
        host: st.host || host,
        port: st.port || port,
        user: st.user || user,
      });
      appendHistory(`[${historyTimestamp()}] ${label}`);
      try {
        await runLogon(connectionRef.current.user, password);
      } catch (e) {
        const message = e instanceof Error ? e.message : "Logon failed";
        appendHistory(`[${historyTimestamp()}] LOGON failed: ${message}`);
        const screen = await api.terminalScreen();
        applyScreen(term, screen);
        throw e;
      }
      term.focus();
    },
    [appendHistory, applyScreen, runLogon],
  );

  const reconnectSession = useCallback(async () => {
    if (sessionAction || waitingForHost || aidInFlightRef.current) return;
    setSessionAction("reconnect");
    try {
      await syncSession(`Reconnected to ${connectionRef.current.host}:${connectionRef.current.port}`);
      showToast("Session reconnected", "success");
    } catch (e) {
      const message = e instanceof Error ? e.message : "Reconnect failed";
      appendHistory(`[${new Date().toLocaleTimeString()}] Reconnect failed: ${message}`);
      showToast(message, "error");
      setStatus((prev) => (prev ? { ...prev, connected: false } : prev));
    } finally {
      setSessionAction(null);
    }
  }, [appendHistory, sessionAction, syncSession, waitingForHost]);

  const newSession = useCallback(async () => {
    if (sessionAction || waitingForHost || aidInFlightRef.current) return;
    setSessionAction("new");
    try {
      await api.terminalDisconnect();
      setStatus((prev) => (prev ? { ...prev, connected: false } : prev));
      await syncSession(`New session on ${connectionRef.current.host}:${connectionRef.current.port}`);
      showToast("New session started", "success");
    } catch (e) {
      const message = e instanceof Error ? e.message : "New session failed";
      appendHistory(`[${new Date().toLocaleTimeString()}] New session failed: ${message}`);
      showToast(message, "error");
    } finally {
      setSessionAction(null);
    }
  }, [appendHistory, sessionAction, syncSession, waitingForHost]);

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
          await api.terminalConnect(DEFAULT_HOST, DEFAULT_PORT, DEFAULT_USER, DEFAULT_PASSWORD);
          st = await api.terminalStatus();
        }
        connectionRef.current = {
          host: st.host || DEFAULT_HOST,
          port: st.port || DEFAULT_PORT,
          user: st.user || DEFAULT_USER,
          password: DEFAULT_PASSWORD,
        };
        setStatus({
          connected: st.connected,
          host: connectionRef.current.host,
          port: connectionRef.current.port,
          user: connectionRef.current.user,
        });
        setSessionHistory([
          `[${historyTimestamp()}] TN3270 connected - ${connectionRef.current.host}:${connectionRef.current.port}`,
        ]);
        try {
          appendHistory(`[${historyTimestamp()}] LOGON ${connectionRef.current.user} (automated)`);
          await api.terminalLogon(connectionRef.current.user, connectionRef.current.password);
          appendHistory(`[${historyTimestamp()}] LOGON complete → READY`);
        } catch {
          // Manual logon — host may already be at READY or awaiting credentials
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
      <div className="flex flex-col gap-2">
        <Button
          variant="secondary"
          size="sm"
          className="w-full justify-center"
          disabled={Boolean(sessionAction) || waitingForHost}
          icon={
            <RefreshCw
              className={cn("h-3.5 w-3.5", sessionAction === "reconnect" && "animate-spin")}
            />
          }
          onClick={() => void reconnectSession()}
        >
          Reconnect
        </Button>
        <Button
          variant="ghost"
          size="sm"
          className="w-full justify-center"
          disabled={Boolean(sessionAction) || waitingForHost}
          icon={<Plus className="h-3.5 w-3.5" />}
          onClick={() => void newSession()}
        >
          New Session
        </Button>
      </div>
    </div>
  );

  const center = (
    <div className="flex h-full min-h-0 items-center justify-center p-4">
      <div className="flex max-h-full flex-col items-center gap-3">
        <div className="relative overflow-hidden rounded-xl border border-zinc-700/70 bg-black shadow-[0_12px_40px_rgba(0,0,0,0.45)] ring-1 ring-white/[0.05]">
          <div
            ref={containerRef}
            className="cursor-text p-1 outline-none [&_.xterm-viewport]:!overflow-hidden [&_.xterm-screen]:overflow-hidden"
            tabIndex={0}
            role="application"
            aria-label="TN3270 terminal"
          />
          {waitingForHost && (
            <div className="pointer-events-none absolute inset-0 flex items-end justify-center pb-4">
              <span className="rounded-lg bg-black/80 px-3 py-1 font-mono text-[10px] text-cx-warning">
                Waiting for host…
              </span>
            </div>
          )}
        </div>
        <div className="flex flex-wrap items-center justify-center gap-1 rounded-xl border border-overlay-strong bg-surface-card/95 px-2 py-1.5 shadow-elevation-2 backdrop-blur-md">
          {PF_KEYS.map((k) => (
            <button
              key={k}
              type="button"
              disabled={waitingForHost}
              onClick={() => void sendAid(`[${k}]`, `button:${k}`)}
              className="rounded-lg px-3 py-1.5 font-mono text-[10px] font-medium text-cx-muted transition-all hover:bg-overlay-muted hover:text-cx-text disabled:opacity-40"
            >
              {k}
            </button>
          ))}
        </div>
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
    <BottomPanelTabs tabs={[{ id: "history", label: "History" }, { id: "capture", label: "Screen Capture" }]} active={bottomTab} onChange={setBottomTab}>
      {bottomTab === "history" && (
        <ul className="max-h-32 space-y-1 overflow-auto font-mono text-xs text-cx-muted">
          {sessionHistory.map((line, i) => (
            <li key={i}>{line}</li>
          ))}
        </ul>
      )}
      {bottomTab === "capture" && (
        <pre className="max-h-32 overflow-auto whitespace-pre-wrap font-mono text-[10px] text-cx-success/70">
          {screenCapture || "No screen data."}
        </pre>
      )}
    </BottomPanelTabs>
  );

  return <ShellPanels left={left} center={center} right={right} bottom={bottom} background="terminal" bottomOpen rightOpen />;
}
