import { useState } from "react";

import { ShellPanels } from "@/design-system/ShellPanels";

import { PageHeader } from "@/design-system/PageHeader";

import { cn } from "@/lib/utils";

import { useSettingsStore } from "@/stores/settingsStore";



const TABS = ["General", "Appearance", "Editor", "Terminal", "AI", "Connections"] as const;



export function SettingsWorkspace() {
  const [tab, setTab] = useState<(typeof TABS)[number]>("General");
  const autoBuildEstate = useSettingsStore((s) => s.autoBuildEstate);
  const setAutoBuildEstate = useSettingsStore((s) => s.setAutoBuildEstate);
  const theme = useSettingsStore((s) => s.theme);
  const setTheme = useSettingsStore((s) => s.setTheme);

  const left = (
    <div className="p-3">
      {TABS.map((t) => (
        <button
          key={t}
          type="button"
          onClick={() => setTab(t)}
          className={cn(
            "relative block w-full rounded-lg px-3 py-2.5 text-left text-xs font-medium transition-colors",
            tab === t ? "bg-white/[0.06] text-cx-text" : "text-cx-muted hover:bg-white/[0.04] hover:text-cx-text",
          )}
        >
          {tab === t && <span className="absolute left-0 top-1/2 h-4 w-[2px] -translate-y-1/2 rounded-r bg-white/50" />}
          {t}
        </button>
      ))}
    </div>
  );

  const center = (
    <div className="p-8 max-w-xl animate-fade-in workspace-bg-settings">
      <PageHeader title={`${tab} Settings`} />
      {tab === "General" && (
        <div className="space-y-5 text-sm">
          <label className="block">
            <span className="text-[11px] font-semibold uppercase tracking-wider text-cx-muted">Product</span>
            <div className="mt-2 rounded-lg border border-white/[0.06] bg-white/[0.02] px-3 py-2">Legacy Studio</div>
          </label>
          <label className="flex items-center gap-3 cursor-pointer">
            <input
              type="checkbox"
              checked={autoBuildEstate}
              onChange={(e) => setAutoBuildEstate(e.target.checked)}
              className="h-4 w-4 rounded border-white/20 bg-white/5 accent-interactive"
            />
            <span className="text-cx-text">Auto-build estate on open</span>
          </label>
        </div>
      )}
      {tab === "Appearance" && (
        <div className="space-y-4 text-sm">
          <label className="text-[11px] font-semibold uppercase tracking-wider text-cx-muted">Theme</label>
          <select
            className="select-premium"
            value={theme}
            onChange={(e) => setTheme(e.target.value as "graphite-dark")}
          >
            <option value="graphite-dark">Graphite Dark (default)</option>
          </select>
        </div>
      )}
      {tab === "AI" && (
        <div className="space-y-4 text-sm">
          <label className="text-[11px] font-semibold uppercase tracking-wider text-cx-muted">OpenAI API Key</label>
          <input type="password" placeholder="Set via OPENAI_API_KEY env" className="input-premium" readOnly title="Configure OPENAI_API_KEY in your environment" />
          <p className="text-xs text-cx-muted">API keys are read from the server environment for security.</p>
        </div>
      )}
      {tab !== "General" && tab !== "Appearance" && tab !== "AI" && (
        <p className="text-sm text-cx-muted">{tab} settings — configure in future release.</p>
      )}
    </div>
  );

  return <ShellPanels left={left} center={center} background="editor" rightOpen={false} />;
}
