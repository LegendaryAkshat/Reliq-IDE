import { useCallback, useEffect, useRef, useState } from "react";

import { Terminal } from "xterm";
import { FitAddon } from "@xterm/addon-fit";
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

const PF_KEYS = ["PF1", "PF3", "PF7", "PF8", "PF12"] as const;

function renderScreen(term: Terminal, lines: string[]) {
  term.clear();
  for (const line of lines) {
    term.writeln(line);
  }
}

export function TerminalWorkspace() {
  const containerRef = useRef<HTMLDivElement>(null);
  const termRef = useRef<Terminal | null>(null);
  const fitRef = useRef<FitAddon | null>(null);
  const [sessionHistory, setSessionHistory] = useState<string[]>([]);
  const [status, setStatus] = useState<{ connected: boolean; host: string; user: string } | null>(null);
  const [screenCapture, setScreenCapture] = useState("");
  const bottomTab = useWorkspaceStore((s) => s.bottomPanelTab);
  const setBottomTab = useWorkspaceStore((s) => s.setBottomPanelTab);

  const refreshScreen = useCallback(async () => {
    const term = termRef.current;
    if (!term) return;
    try {
      const screen = await api.terminalScreen();
      renderScreen(term, screen.text ?? []);
      setScreenCapture((screen.text ?? []).join("\n"));
    } catch (e) {
      term.writeln(`\r\n[screen error: ${e instanceof Error ? e.message : "unknown"}]`);
    }
  }, []);

  const sendKeys = useCallback(
    async (text: string, label?: string) => {
      const line = `[${new Date().toLocaleTimeString()}] ${label ?? text}`;
      setSessionHistory((prev) => [...prev, line]);
      try {
        await api.terminalSend(text);
        await refreshScreen();
      } catch (e) {
        showToast(e instanceof Error ? e.message : "Send failed", "error");
      }
    },
    [refreshScreen],
  );

  useEffect(() => {
    if (!containerRef.current) return;
    const term = new Terminal({
      theme: {
        background: "#0a0908",
        foreground: "#33ff66",
        cursor: "#33ff66",
        selectionBackground: "#33ff6633",
      },
      fontFamily: '"IBM Plex Mono", monospace',
      fontSize: 13,
      cursorBlink: true,
    });
    const fit = new FitAddon();
    term.loadAddon(fit);
    term.open(containerRef.current);
    fit.fit();
    termRef.current = term;
    fitRef.current = fit;

    void (async () => {
      try {
        let st = await api.terminalStatus();
        if (!st.connected) {
          await api.terminalConnect("mainframe.lpar.com", 23, "IBMUSER");
          st = await api.terminalStatus();
        }
        setStatus({ connected: st.connected, host: st.host, user: st.user });
        setSessionHistory([`Session connected — ${st.host}:${st.port} as ${st.user}`]);
        await refreshScreen();
      } catch (e) {
        setSessionHistory([`Connection failed: ${e instanceof Error ? e.message : "unknown"}`]);
      }
    })();

    term.onData((data) => {
      if (data === "\r") {
        void sendKeys("[ENTER]", "Enter");
      } else if (data >= " ") {
        void sendKeys(data, `Key: ${JSON.stringify(data)}`);
      }
    });

    const ro = new ResizeObserver(() => fit.fit());
    ro.observe(containerRef.current);
    return () => {
      ro.disconnect();
      term.dispose();
      termRef.current = null;
    };
  }, [refreshScreen, sendKeys]);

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
      </Card>
    </div>
  );

  const center = (
    <div className="relative h-full p-3">
      <div className="absolute inset-3 overflow-hidden rounded-xl border border-overlay shadow-elevation-3">
        <div ref={containerRef} className="h-full" />
      </div>
      <div className="absolute bottom-6 left-1/2 flex -translate-x-1/2 gap-1 rounded-xl border border-overlay-strong bg-surface-card/95 px-2 py-1.5 shadow-elevation-2 backdrop-blur-md">
        {PF_KEYS.map((k) => (
          <button
            key={k}
            type="button"
            onClick={() => void sendKeys(`[${k}]`, k)}
            className="rounded-lg px-3 py-1.5 font-mono text-[10px] font-medium text-cx-muted transition-all hover:bg-overlay-muted hover:text-cx-text"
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
        Press Enter at the TSO/E logon panel, then type ISPF at the READY prompt. PF3 backs out one screen.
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
        <pre className="max-h-32 overflow-auto whitespace-pre-wrap font-mono text-[10px] text-cx-success/70">{screenCapture || "No screen data."}</pre>
      )}
    </BottomPanelTabs>
  );

  return <ShellPanels left={left} center={center} right={right} bottom={bottom} background="terminal" bottomOpen rightOpen />;
}
