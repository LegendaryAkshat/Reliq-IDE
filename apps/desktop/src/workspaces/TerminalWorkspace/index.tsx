import { useCallback, useEffect, useRef, useState } from "react";
import { Loader2, LogOut, Plug, Plus, RefreshCw } from "lucide-react";

import { Terminal } from "xterm";
import "xterm/css/xterm.css";

import { api } from "@/api/client";
import { MainframeConnectionDialog } from "@/components/MainframeConnectionDialog";
import {
  applyMainframeConnection,
  type MainframeConnectionConfig,
} from "@/lib/mainframeConnection";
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

type ConnectionRef = {
  host: string;
  port: number;
  user: string;
  password: string;
  ftpPort: number;
};

function toConnectionRef(config: MainframeConnectionConfig): ConnectionRef {
  return {
    host: config.host,
    port: config.tn3270Port,
    user: config.user,
    password: config.password,
    ftpPort: config.ftpPort,
  };
}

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
  const connectionRef = useRef<ConnectionRef>({
    host: "",
    port: 3270,
    user: "",
    password: "",
    ftpPort: 2121,
  });
  const [sessionHistory, setSessionHistory] = useState<string[]>([]);
  const [status, setStatus] = useState<{ connected: boolean; host: string; user: string; port?: number } | null>(null);
  const [screenCapture, setScreenCapture] = useState("");
  const [focused, setFocused] = useState(false);
  const [waitingForHost, setWaitingForHost] = useState(false);
  const [connecting, setConnecting] = useState(false);
  const [connectingMessage, setConnectingMessage] = useState("Connecting…");
  const [sessionAction, setSessionAction] = useState<"connect" | "reconnect" | "new" | "logoff" | null>(null);
  const [credentialDialogOpen, setCredentialDialogOpen] = useState(false);
  const [credentialDialogMode, setCredentialDialogMode] = useState<"connect" | "reconnect" | "new">("connect");
  const mainframeConnection = useWorkspaceStore((s) => s.mainframeConnection);
  const setMainframeConnection = useWorkspaceStore((s) => s.setMainframeConnection);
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
    async (label: string, config?: MainframeConnectionConfig) => {
      const term = termRef.current;
      if (!term) return;

      const active = config ? toConnectionRef(config) : connectionRef.current;
      if (!active.host || !active.user) {
        throw new Error("Mainframe connection credentials are required.");
      }

      connectionRef.current = active;
      await applyMainframeConnection({
        host: active.host,
        tn3270Port: active.port,
        ftpPort: active.ftpPort,
        user: active.user,
        password: active.password,
      });
      const st = await api.terminalStatus();
      connectionRef.current = {
        host: st.host || active.host,
        port: st.port || active.port,
        user: st.user || active.user,
        password: active.password,
        ftpPort: active.ftpPort,
      };
      setStatus({
        connected: st.connected,
        host: st.host || active.host,
        port: st.port || active.port,
        user: st.user || active.user,
      });
      appendHistory(`[${historyTimestamp()}] ${label}`);
      if (!st.connected) {
        throw new Error(`Mainframe offline — no TN3270 listener at ${connectionRef.current.host}:${connectionRef.current.port}`);
      }
      try {
        await runLogon(connectionRef.current.user, connectionRef.current.password);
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

  const openCredentialDialog = useCallback(
    (mode: "connect" | "reconnect" | "new") => {
      setCredentialDialogMode(mode);
      setCredentialDialogOpen(true);
    },
    [],
  );

  const refreshTerminalLayout = useCallback((term: Terminal) => {
    term.resize(TN3270_COLS, TN3270_ROWS);
  }, []);

  const paintTerminalScreen = useCallback(
    async (term: Terminal) => {
      refreshTerminalLayout(term);
      const screen = await api.terminalScreen();
      applyScreen(term, screen);
      requestAnimationFrame(() => refreshTerminalLayout(term));
    },
    [applyScreen, refreshTerminalLayout],
  );
  const paintTerminalScreenRef = useRef(paintTerminalScreen);
  paintTerminalScreenRef.current = paintTerminalScreen;
  const refreshTerminalLayoutRef = useRef(refreshTerminalLayout);
  refreshTerminalLayoutRef.current = refreshTerminalLayout;

  const handleCredentialSubmit = useCallback(
    async (config: MainframeConnectionConfig) => {
      setMainframeConnection(config);
      connectionRef.current = toConnectionRef(config);
      setCredentialDialogOpen(false);

      const progressLabel =
        credentialDialogMode === "reconnect"
          ? "Reconnecting…"
          : credentialDialogMode === "new"
            ? "Starting session…"
            : "Connecting…";

      setConnectingMessage(progressLabel);
      setConnecting(true);
      appendHistory(`[${historyTimestamp()}] ${progressLabel}`);

      try {
        if (credentialDialogMode === "new") {
          await api.terminalDisconnect();
          setStatus((prev) => (prev ? { ...prev, connected: false } : prev));
        }

        const label =
          credentialDialogMode === "reconnect"
            ? `Reconnected to ${config.host}:${config.tn3270Port}`
            : credentialDialogMode === "new"
              ? `New session on ${config.host}:${config.tn3270Port}`
              : `TN3270 connected - ${config.host}:${config.tn3270Port}`;

        await syncSession(label, config);

        const term = termRef.current;
        if (term) {
          await paintTerminalScreen(term);
          term.focus();
        }

        if (credentialDialogMode === "reconnect") {
          showToast("Session reconnected", "success");
        } else if (credentialDialogMode === "new") {
          showToast("New session started", "success");
        } else {
          showToast("Connected to mainframe", "success");
        }
      } finally {
        setConnecting(false);
        setSessionAction(null);
      }
    },
    [credentialDialogMode, paintTerminalScreen, setMainframeConnection, syncSession, appendHistory],
  );

  const connectSession = useCallback(() => {
    if (sessionAction || waitingForHost || aidInFlightRef.current) return;
    setSessionAction("connect");
    openCredentialDialog("connect");
  }, [openCredentialDialog, sessionAction, waitingForHost]);
  const reconnectSession = useCallback(() => {
    if (sessionAction || waitingForHost || aidInFlightRef.current) return;
    setSessionAction("reconnect");
    openCredentialDialog("reconnect");
  }, [openCredentialDialog, sessionAction, waitingForHost]);
  const newSession = useCallback(() => {
    if (sessionAction || waitingForHost || aidInFlightRef.current) return;
    setSessionAction("new");
    openCredentialDialog("new");
  }, [openCredentialDialog, sessionAction, waitingForHost]);

  const logoffSession = useCallback(async () => {
    if (sessionAction || waitingForHost || aidInFlightRef.current || !status?.connected) return;
    setSessionAction("logoff");
    appendHistory(`[${historyTimestamp()}] LOGOFF requested`);
    try {
      try {
        await api.terminalAid("LOGOFF");
        await sleep(200);
        await api.terminalAid("[ENTER]");
        await sleep(400);
      } catch {
        // Best-effort TSO logoff — proceed with disconnect.
      }
      await api.terminalDisconnect();
      setStatus((prev) =>
        prev
          ? { ...prev, connected: false }
          : { connected: false, host: connectionRef.current.host, user: connectionRef.current.user, port: connectionRef.current.port },
      );
      const term = termRef.current;
      if (term) {
        term.clear();
        term.write("\x1b[2J\x1b[H");
        refreshTerminalLayout(term);
      }
      screenTextRef.current = "";
      setScreenCapture("");
      appendHistory(`[${historyTimestamp()}] Session logged off and disconnected`);
      showToast("Logged off", "success");
    } catch (e) {
      const message = e instanceof Error ? e.message : "Logoff failed";
      appendHistory(`[${historyTimestamp()}] LOGOFF failed: ${message}`);
      showToast(message, "error");
    } finally {
      setSessionAction(null);
    }
  }, [appendHistory, refreshTerminalLayout, sessionAction, status?.connected, waitingForHost]);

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
    refreshTerminalLayoutRef.current(term);
    term.focus();
    termRef.current = term;

    const resizeObserver = new ResizeObserver(() => {
      if (termRef.current) {
        refreshTerminalLayoutRef.current(termRef.current);
      }
    });
    resizeObserver.observe(container);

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

    let cancelled = false;
    void (async () => {
      try {
        const stored = useWorkspaceStore.getState().mainframeConnection;
        const st = await api.terminalStatus();
        if (cancelled) return;

        if (st.connected) {
          const cfg = stored ?? {
            host: st.host,
            tn3270Port: st.port || 3270,
            ftpPort: 2121,
            user: st.user,
            password: connectionRef.current.password,
          };
          connectionRef.current = toConnectionRef(cfg);
          setStatus({
            connected: true,
            host: st.host || cfg.host,
            port: st.port || cfg.tn3270Port,
            user: st.user || cfg.user,
          });
          setSessionHistory([
            `[${historyTimestamp()}] TN3270 connected - ${connectionRef.current.host}:${connectionRef.current.port}`,
          ]);
          await paintTerminalScreenRef.current(term);
          if (!cancelled) focusTerminal();
          return;
        }

        if (stored) {
          connectionRef.current = toConnectionRef(stored);
          setStatus({
            connected: false,
            host: stored.host,
            port: stored.tn3270Port,
            user: stored.user,
          });
        }

        setSessionHistory([
          `[${historyTimestamp()}] Not connected — click Connect when you want a TN3270 session.`,
        ]);
      } catch (e) {
        if (!cancelled) {
          const message = e instanceof Error ? e.message : "unknown";
          setSessionHistory([`Session check failed: ${message}`]);
        }
      }
    })();

    return () => {
      cancelled = true;
      resizeObserver.disconnect();
      container.removeEventListener("mousedown", focusTerminal);
      container.removeEventListener("click", onCellClick);
      term.dispose();
      if (termRef.current === term) {
        termRef.current = null;
      }
    };
  }, []);

  const dialogInitial =
    mainframeConnection ??
    (connectionRef.current.host
      ? {
          host: connectionRef.current.host,
          tn3270Port: connectionRef.current.port,
          ftpPort: connectionRef.current.ftpPort,
          user: connectionRef.current.user,
          password: connectionRef.current.password,
        }
      : null);

  const left = (
    <div className="p-4 text-xs space-y-3">
      <h2 className="text-[11px] font-semibold uppercase tracking-wider text-cx-muted">Sessions</h2>
      <Card padding="sm" className="border-interactive/25 bg-interactive-muted">
        <div className="flex items-center justify-between">
          <span className="font-medium text-cx-text">{status?.host || "LPAR"}</span>
          <StatusChip
            status={connecting ? "running" : status?.connected ? "connected" : "offline"}
            label={connecting ? connectingMessage.replace("…", "") : status?.connected ? "Active" : "Offline"}
          />
        </div>
        <p className="mt-1 font-mono text-[10px] text-cx-muted">
          TN3270 · {status?.user ?? "—"}
          {status?.port ? ` · :${status.port}` : ""}
        </p>
        {connecting && (
          <p className="mt-2 flex items-center gap-1.5 text-[10px] text-interactive">
            <Loader2 className="h-3 w-3 animate-spin shrink-0" />
            {connectingMessage}
          </p>
        )}
        {!connecting && !focused && (
          <p className="mt-2 text-[10px] text-cx-warning">Click the terminal panel to enable keyboard input.</p>
        )}
        {!connecting && waitingForHost && (
          <p className="mt-2 text-[10px] text-cx-warning">Waiting for host response…</p>
        )}
      </Card>
      <div className="flex flex-col gap-2">
        {!status?.connected ? (
          <Button
            variant="secondary"
            size="sm"
            className="w-full justify-center"
            disabled={Boolean(sessionAction) || waitingForHost || connecting}
            icon={
              connecting ? (
                <Loader2 className="h-3.5 w-3.5 animate-spin" />
              ) : (
                <Plug className="h-3.5 w-3.5" />
              )
            }
            onClick={connectSession}
          >
            {connecting ? connectingMessage : "Connect"}
          </Button>
        ) : (
          <>
            <Button
              variant="secondary"
              size="sm"
              className="w-full justify-center"
              disabled={Boolean(sessionAction) || waitingForHost || connecting}
              icon={
                <RefreshCw
                  className={cn("h-3.5 w-3.5", (sessionAction === "reconnect" || connecting) && "animate-spin")}
                />
              }
              onClick={reconnectSession}
            >
              Reconnect
            </Button>
            <Button
              variant="ghost"
              size="sm"
              className="w-full justify-center"
              disabled={Boolean(sessionAction) || waitingForHost}
              icon={<Plus className="h-3.5 w-3.5" />}
              onClick={newSession}
            >
              New Session
            </Button>
            <Button
              variant="ghost"
              size="sm"
              className="w-full justify-center text-cx-warning hover:text-cx-warning"
              disabled={Boolean(sessionAction) || waitingForHost}
              icon={
                <LogOut
                  className={cn("h-3.5 w-3.5", sessionAction === "logoff" && "animate-pulse")}
                />
              }
              onClick={() => void logoffSession()}
            >
              Logoff
            </Button>
          </>
        )}
      </div>
    </div>
  );

  const center = (
    <div className="relative flex h-full min-h-0 items-center justify-center p-4">
      <div className="flex max-h-full flex-col items-center gap-3">
        <div className="relative overflow-hidden rounded-xl border border-overlay bg-surface-canvas shadow-[0_12px_40px_rgba(0,0,0,0.45)] ring-1 ring-overlay-strong">
          <div
            ref={containerRef}
            className="cursor-text p-1 outline-none [&_.xterm-viewport]:!overflow-hidden [&_.xterm-screen]:overflow-hidden"
            tabIndex={0}
            role="application"
            aria-label="TN3270 terminal"
          />
          {(connecting || waitingForHost) && (
            <div className="pointer-events-none absolute inset-0 flex items-center justify-center bg-black/75">
              <span className="flex items-center gap-2 rounded-lg bg-black/90 px-4 py-2 font-mono text-xs text-cx-warning shadow-lg">
                <Loader2 className="h-4 w-4 animate-spin shrink-0 text-interactive" />
                {connecting ? connectingMessage : "Waiting for host…"}
              </span>
            </div>
          )}
        </div>
        <div className="flex flex-wrap items-center justify-center gap-1 rounded-xl border border-overlay-strong bg-surface-card/95 px-2 py-1.5 shadow-elevation-2 backdrop-blur-md">
          {PF_KEYS.map((k) => (
            <button
              key={k}
              type="button"
              disabled={waitingForHost || connecting}
              onClick={() => void sendAid(`[${k}]`, `button:${k}`)}
              className="rounded-lg px-3 py-1.5 font-mono text-[10px] font-medium text-cx-muted transition-all hover:bg-overlay-muted hover:text-cx-text disabled:opacity-40"
            >
              {k}
            </button>
          ))}
        </div>
      </div>
      <MainframeConnectionDialog
        open={credentialDialogOpen}
        overlay="panel"
        title={
          credentialDialogMode === "reconnect"
            ? "Reconnect session"
            : credentialDialogMode === "new"
              ? "New session"
              : "Connect to mainframe"
        }
        description="Provide TN3270 logon URL, FTP port, and credentials for your LPAR or emulator."
        initial={dialogInitial}
        submitLabel={
          credentialDialogMode === "reconnect"
            ? "Reconnect"
            : credentialDialogMode === "new"
              ? "Start session"
              : "Connect"
        }
        onClose={() => {
          setCredentialDialogOpen(false);
          setSessionAction(null);
        }}
        onSubmit={async (config) => {
          try {
            await handleCredentialSubmit(config);
          } catch (e) {
            const message = e instanceof Error ? e.message : "Connection failed";
            appendHistory(`[${historyTimestamp()}] ${credentialDialogMode} failed: ${message}`);
            showToast(message, "error");
            setStatus((prev) => (prev ? { ...prev, connected: false } : prev));
            throw e;
          }
        }}
      />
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
