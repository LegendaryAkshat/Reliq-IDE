import { useState } from "react";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { Check, Loader2 } from "lucide-react";

import { api } from "@/api/client";
import { ShellPanels } from "@/design-system/ShellPanels";
import { PageHeader } from "@/design-system/PageHeader";
import { AiSettingsPanel } from "@/components/AiSettingsPanel";
import { StatusChip } from "@/design-system/StatusChip";
import { cn } from "@/lib/utils";
import { THEME_OPTIONS, type AppTheme } from "@/lib/theme";
import { useSettingsStore } from "@/stores/settingsStore";
import { useWorkspaceStore } from "@/stores/workspaceStore";

const TABS = ["General", "Appearance", "Editor", "Terminal", "AI", "Memory", "Connections"] as const;

export function SettingsWorkspace() {
  const [tab, setTab] = useState<(typeof TABS)[number]>("General");
  const projectId = useWorkspaceStore((s) => s.projectId);
  const autoBuildEstate = useSettingsStore((s) => s.autoBuildEstate);
  const setAutoBuildEstate = useSettingsStore((s) => s.setAutoBuildEstate);
  const demoMode = useSettingsStore((s) => s.demoMode);
  const setDemoMode = useSettingsStore((s) => s.setDemoMode);
  const theme = useSettingsStore((s) => s.theme);
  const setTheme = useSettingsStore((s) => s.setTheme);
  const qc = useQueryClient();

  const { data: inventory } = useQuery({
    queryKey: ["kb-inventory", projectId],
    queryFn: () => api.knowledgeInventory(projectId!),
    enabled: !!projectId && tab === "AI",
  });

  const { data: terminalStatus, isLoading: terminalLoading } = useQuery({
    queryKey: ["terminal-status"],
    queryFn: () => api.terminalStatus(),
    enabled: tab === "Terminal",
  });

  const { data: memorySettings } = useQuery({
    queryKey: ["memory-settings", projectId],
    queryFn: () => api.memorySettings(projectId!),
    enabled: !!projectId && tab === "Memory",
  });

  const left = (
    <div className="p-3">
      {TABS.map((t) => (
        <button
          key={t}
          type="button"
          onClick={() => setTab(t)}
          className={cn(
            "relative block w-full rounded-lg px-3 py-2.5 text-left text-xs font-medium transition-colors",
            tab === t ? "bg-overlay-muted text-cx-text" : "text-cx-muted hover:bg-overlay-hover hover:text-cx-text",
          )}
        >
          {tab === t && <span className="absolute left-0 top-1/2 h-4 w-[2px] -translate-y-1/2 rounded-r bg-overlay-accent" />}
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
            <div className="mt-2 rounded-lg border border-overlay bg-overlay-subtle px-3 py-2">Reliq</div>
          </label>
          <label className="flex items-center gap-3 cursor-pointer">
            <input
              type="checkbox"
              checked={autoBuildEstate}
              onChange={(e) => setAutoBuildEstate(e.target.checked)}
              className="h-4 w-4 rounded border-overlay-strong bg-overlay-subtle accent-interactive"
            />
            <span className="text-cx-text">Auto-build estate on open</span>
          </label>
          <label className="flex items-center gap-3 cursor-pointer">
            <input
              type="checkbox"
              checked={demoMode}
              onChange={(e) => setDemoMode(e.target.checked)}
              className="h-4 w-4 rounded border-overlay-strong bg-overlay-subtle accent-interactive"
            />
            <span className="text-cx-text">Show guided tour on CardDemo open</span>
          </label>
        </div>
      )}
      {tab === "Appearance" && (
        <div className="space-y-5 text-sm">
          <div>
            <p className="text-[11px] font-semibold uppercase tracking-wider text-cx-muted">Theme</p>
            <p className="mt-1 text-xs text-cx-muted">Choose a color theme for the entire IDE.</p>
          </div>
          <div className="grid gap-3" role="radiogroup" aria-label="Color theme">
            {THEME_OPTIONS.map((option) => {
              const selected = theme === option.id;
              return (
                <button
                  key={option.id}
                  type="button"
                  role="radio"
                  aria-checked={selected}
                  onClick={() => setTheme(option.id)}
                  className={cn(
                    "group flex w-full items-start gap-4 rounded-xl border p-4 text-left transition-all",
                    selected
                      ? "border-interactive bg-interactive-muted shadow-elevation-1 ring-1 ring-interactive/30"
                      : "border-overlay bg-surface-card hover:border-overlay-strong hover:bg-overlay-subtle",
                  )}
                >
                  <div className="flex shrink-0 overflow-hidden rounded-lg border border-overlay shadow-sm">
                    {option.swatches.map((color, i) => (
                      <span
                        key={i}
                        className="h-10 w-5 first:rounded-l-lg last:rounded-r-lg"
                        style={{ backgroundColor: color }}
                      />
                    ))}
                  </div>
                  <div className="min-w-0 flex-1">
                    <div className="flex items-center gap-2">
                      <span className="font-medium text-cx-text">{option.label}</span>
                      {option.id === "graphite-dark" && (
                        <span className="rounded border border-overlay bg-overlay-subtle px-1.5 py-0.5 text-[10px] text-cx-muted">
                          default
                        </span>
                      )}
                      {selected && <Check className="h-4 w-4 shrink-0 text-interactive" aria-hidden />}
                    </div>
                    <p className="mt-1 text-xs leading-relaxed text-cx-muted">{option.description}</p>
                  </div>
                </button>
              );
            })}
          </div>
          <label className="block">
            <span className="sr-only">Theme</span>
            <select
              className="select-premium mt-1"
              value={theme}
              onChange={(e) => setTheme(e.target.value as AppTheme)}
            >
              {THEME_OPTIONS.map((option) => (
                <option key={option.id} value={option.id}>
                  {option.label}
                  {option.id === "graphite-dark" ? " (default)" : ""}
                </option>
              ))}
            </select>
          </label>
        </div>
      )}
      {tab === "Editor" && (
        <p className="text-sm text-cx-muted">Editor uses the workspace monospace stack and file-type preview from the estate index.</p>
      )}
      {tab === "Terminal" && (
        <div className="space-y-4 text-sm">
          {terminalLoading ? (
            <Loader2 className="animate-spin text-cx-muted" size={20} />
          ) : (
            <>
              <div className="flex items-center gap-2">
                <span className="text-[11px] font-semibold uppercase tracking-wider text-cx-muted">Session</span>
                <StatusChip status={terminalStatus?.connected ? "healthy" : "unknown"} label={terminalStatus?.connected ? "Connected" : "Disconnected"} />
              </div>
              <label className="block">
                <span className="text-xs text-cx-muted">Host</span>
                <input readOnly className="input-premium mt-1 font-mono" value={terminalStatus?.host ?? "—"} />
              </label>
              <label className="block">
                <span className="text-xs text-cx-muted">Port</span>
                <input readOnly className="input-premium mt-1 font-mono" value={String(terminalStatus?.port ?? "—")} />
              </label>
              <label className="block">
                <span className="text-xs text-cx-muted">User</span>
                <input readOnly className="input-premium mt-1 font-mono" value={terminalStatus?.user ?? "—"} />
              </label>
            </>
          )}
        </div>
      )}
      {tab === "AI" && (
        <AiSettingsPanel
          inventory={
            inventory as {
              stats?: Record<string, unknown>;
              file_count?: number;
              edge_count?: number;
              vector_index_built?: boolean;
            }
          }
        />
      )}
      {tab === "Memory" && (
        <div className="space-y-5 text-sm">
          <label className="block">
            <span className="text-[11px] font-semibold uppercase tracking-wider text-cx-muted">
              Execution memory database
            </span>
            <input
              readOnly
              className="input-premium mt-2 font-mono text-xs"
              value={memorySettings?.db_path ?? "Open a project to view the memory database path."}
            />
          </label>
          <label className="flex items-center gap-3">
            <input
              type="checkbox"
              checked={memorySettings?.reuse_enabled ?? true}
              readOnly
              className="h-4 w-4 rounded border-overlay-strong bg-overlay-subtle accent-interactive"
            />
            <span className="text-cx-text">Artifact reuse enabled</span>
          </label>
          <button
            type="button"
            className="rounded-lg border border-overlay px-3 py-2 text-xs font-medium text-cx-text hover:bg-overlay-hover"
            disabled={!projectId}
            onClick={async () => {
              if (!projectId) return;
              await api.memoryClearReuse(projectId);
              await qc.invalidateQueries({ queryKey: ["memory-status", projectId] });
              await qc.invalidateQueries({ queryKey: ["memory-metrics", projectId] });
            }}
          >
            Clear reuse cache
          </button>
        </div>
      )}
      {tab === "Connections" && (
        <p className="text-sm text-cx-muted">Manage mainframe connections in the Connection Manager workspace.</p>
      )}
    </div>
  );

  return <ShellPanels left={left} center={center} background="editor" rightOpen={false} />;
}
