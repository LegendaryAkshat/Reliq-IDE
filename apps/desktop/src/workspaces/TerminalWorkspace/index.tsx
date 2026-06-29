import { useEffect, useRef, useState } from "react";

import { Terminal } from "xterm";

import { FitAddon } from "@xterm/addon-fit";

import "xterm/css/xterm.css";

import { ShellPanels } from "@/design-system/ShellPanels";

import { AICard } from "@/design-system/AICard";

import { StatusChip } from "@/design-system/StatusChip";

import { BottomPanelTabs } from "@/shell/BottomPanel";

import { useWorkspaceStore } from "@/stores/workspaceStore";

import { Card } from "@/design-system/Card";

import { SectionLabel } from "@/design-system/SectionLabel";

import { showToast } from "@/lib/toast";



const MOCK_3270 = `

 ╔══════════════════════════════════════════════════════════════════════╗

 ║  IBM Z/OS  TN3270 — DEV LPAR                          2026-06-28    ║

 ╠══════════════════════════════════════════════════════════════════════╣

 ║                                                                      ║

 ║   PAYROLL APPLICATION MENU                                           ║

 ║                                                                      ║

 ║   1. Run Monthly Payroll                                             ║

 ║   2. View Employee Records                                           ║

 ║   3. JCL Job Status                                                  ║

 ║   4. Dataset Browser                                                 ║

 ║                                                                      ║

 ║   Selection ===> _                                                   ║

 ║                                                                      ║

 ║   PF1=Help  PF3=Exit  PF7=Up  PF8=Down  PF12=Cancel                  ║

 ╚══════════════════════════════════════════════════════════════════════╝

`;



const PF_ACTIONS: Record<string, { label: string; message: string }> = {
  PF1: { label: "Help", message: "PF1 Help — Mock TN3270 help panel displayed." },
  PF3: { label: "Exit", message: "PF3 Exit — Session would terminate (mock)." },
  PF7: { label: "Page Up", message: "PF7 Page Up — Scrolled up one page (mock)." },
  PF8: { label: "Page Down", message: "PF8 Page Down — Scrolled down one page (mock)." },
  PF12: { label: "Cancel", message: "PF12 Cancel — Current operation cancelled (mock)." },
};



export function TerminalWorkspace() {
  const containerRef = useRef<HTMLDivElement>(null);
  const termRef = useRef<Terminal | null>(null);
  const [sessionHistory, setSessionHistory] = useState<string[]>(["Session started — mock TN3270"]);
  const bottomTab = useWorkspaceStore((s) => s.bottomPanelTab);
  const setBottomTab = useWorkspaceStore((s) => s.setBottomPanelTab);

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
    term.write(MOCK_3270.replace(/\r?\n/g, "\r\n"));
    term.write("\r\n DEV01> ");
    termRef.current = term;
    const ro = new ResizeObserver(() => fit.fit());
    ro.observe(containerRef.current);
    return () => {
      ro.disconnect();
      term.dispose();
      termRef.current = null;
    };
  }, []);

  function handlePfKey(key: string) {
    const action = PF_ACTIONS[key];
    if (!action) return;
    const line = `[${new Date().toLocaleTimeString()}] ${action.message}`;
    setSessionHistory((prev) => [...prev, line]);
    termRef.current?.writeln(`\r\n${action.message}`);
    termRef.current?.write("\r\n DEV01> ");
    showToast(`${key}: ${action.label} (mock TN3270)`, "info");
  }

  const pfKeys = ["PF1", "PF3", "PF7", "PF8", "PF12"];

  const left = (
    <div className="p-4 text-xs space-y-3">
      <h2 className="text-[11px] font-semibold uppercase tracking-wider text-cx-muted">Sessions</h2>
      <Card padding="sm" className="border-interactive/25 bg-interactive-muted">
        <div className="flex items-center justify-between">
          <span className="font-medium text-cx-text">DEV LPAR</span>
          <StatusChip status="connected" label="Active" />
        </div>
        <p className="mt-1 font-mono text-[10px] text-cx-muted">TN3270 · Port 23</p>
      </Card>
    </div>
  );

  const center = (
    <div className="relative h-full p-3">
      <div className="absolute inset-3 rounded-xl border border-white/[0.06] shadow-elevation-3 overflow-hidden">
        <div ref={containerRef} className="h-full" />
      </div>
      <div className="absolute bottom-6 left-1/2 flex -translate-x-1/2 gap-1 rounded-xl border border-white/10 bg-surface-card/95 px-2 py-1.5 shadow-elevation-2 backdrop-blur-md">
        {pfKeys.map((k) => (
          <button
            key={k}
            type="button"
            title={PF_ACTIONS[k]?.label}
            onClick={() => handlePfKey(k)}
            className="rounded-lg px-3 py-1.5 font-mono text-[10px] font-medium text-cx-muted transition-all hover:bg-white/[0.06] hover:text-cx-text"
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
      <AICard title="Navigation Help" confidence={87}>
        Navigate to PAYROLL application menu. Use option 3 for JCL job status.
      </AICard>
    </div>
  );

  const bottom = (
    <BottomPanelTabs tabs={[{ id: "history", label: "History" }, { id: "capture", label: "Screen Capture" }]} active={bottomTab} onChange={setBottomTab}>
      {bottomTab === "history" && (
        <ul className="font-mono text-xs text-cx-muted space-y-1 max-h-32 overflow-auto">
          {sessionHistory.map((line, i) => (
            <li key={i}>{line}</li>
          ))}
        </ul>
      )}
      {bottomTab === "capture" && (
        <pre className="font-mono text-[10px] text-cx-success/70 whitespace-pre-wrap max-h-32 overflow-auto">{MOCK_3270.trim()}</pre>
      )}
    </BottomPanelTabs>
  );

  return <ShellPanels left={left} center={center} right={right} bottom={bottom} background="terminal" bottomOpen rightOpen />;
}
