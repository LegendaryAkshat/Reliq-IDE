import { useEffect, useRef, useState } from "react";
import { useNavigate } from "@tanstack/react-router";
import { CheckCircle2, Clock, FolderOpen, Loader2, Play, Sparkles } from "lucide-react";
import { api, waitForBackendDetailed } from "@/api/client";
import { isTauri, pickFolder } from "@/lib/tauri";
import { isGuidedTourEnabled, startDemoSession } from "@/lib/demoMode";
import { useWorkspaceStore } from "@/stores/workspaceStore";
import { useSettingsStore } from "@/stores/settingsStore";
import { Button } from "@/design-system/Button";
import { Card } from "@/design-system/Card";
import { StatusChip } from "@/design-system/StatusChip";
import { ProductBrand } from "@/design-system/ProductBrand";

const SAMPLE_ESTATE_PATH = "C:\\Github\\aws-mainframe-modernization-carddemo";

const CAPABILITIES = [
  "Dependency graphs across COBOL, JCL, and copybooks",
  "Semantic program intelligence with risk scoring",
  "Program briefs with estate-grounded AI summaries",
];

export function WelcomeScreen() {
  const navigate = useNavigate();
  const setProject = useWorkspaceStore((s) => s.setProject);
  const setBackendReady = useWorkspaceStore((s) => s.setBackendReady);
  const setEstateBuilding = useWorkspaceStore((s) => s.setEstateBuilding);
  const setEstateReady = useWorkspaceStore((s) => s.setEstateReady);
  const backendReady = useWorkspaceStore((s) => s.backendReady);
  const recent = useWorkspaceStore((s) => s.recentWorkspaces);
  const loadRecent = useWorkspaceStore((s) => s.loadRecentWorkspaces);
  const autoBuildEstate = useSettingsStore((s) => s.autoBuildEstate);

  const [pathInput, setPathInput] = useState("");
  const [error, setError] = useState("");
  const [loading, setLoading] = useState(false);
  const [status, setStatus] = useState("");
  const pathRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    waitForBackendDetailed(40, 400).then((result) => setBackendReady(result.ready));
  }, [setBackendReady]);

  function resolvePath(): string {
    return pathInput.trim() || pathRef.current?.value.trim() || "";
  }

  async function openProject(rootPath: string, name?: string, options?: { cardDemo?: boolean }) {
    setError("");
    setStatus("");
    setLoading(true);
    try {
      setStatus("Connecting…");
      const backend = await waitForBackendDetailed(40, 400);
      setBackendReady(backend.ready);
      if (!backend.ready) {
        setError(backend.error ?? "Services are starting. Please wait a moment and try again.");
        return;
      }
      setStatus("Opening workspace…");
      const reg = await api.registerProject(rootPath, name);
      setProject(reg.project_id, reg.root_path, name || reg.name);

      const shouldBuild = autoBuildEstate || options?.cardDemo;
      if (shouldBuild) {
        setEstateBuilding(true);
        try {
          setStatus("Indexing COBOL and JCL sources…");
          const reindex = await api.reindex(reg.project_id);
          setStatus(`Indexed ${reindex.file_count.toLocaleString()} files — building estate graph…`);
          await api.estateBuild(reg.project_id);
          void api.ragEnsure(reg.project_id).catch(() => {});
          setEstateReady(true);
        } catch {
          setStatus("Estate build encountered an issue — you can rebuild from the dashboard.");
        } finally {
          setEstateBuilding(false);
        }
      }

      if (isGuidedTourEnabled() || options?.cardDemo) {
        startDemoSession();
      }

      void navigate({ to: "/workspace", replace: true });
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to open project");
    } finally {
      setLoading(false);
      setStatus("");
    }
  }

  async function handleBrowse() {
    const picked = await pickFolder();
    if (picked) await openProject(picked);
  }

  function handleOpen() {
    const path = resolvePath();
    if (!path) {
      setError("Enter a folder path first.");
      return;
    }
    void openProject(path);
  }

  function handleOpenCardDemo() {
    void openProject(SAMPLE_ESTATE_PATH, "CardDemo", { cardDemo: true });
  }

  const sampleRecent = recent[0];

  if (!isTauri()) {
    return (
      <div className="flex h-full items-center justify-center p-8">
        <Card padding="lg" elevated className="max-w-lg text-center">
          <h2 className="text-sm font-semibold text-cx-text">Desktop app required</h2>
          <p className="mt-2 text-sm text-cx-muted">
            The workspace backend runs inside the Reliq desktop shell. Close this browser tab and run{" "}
            <code className="font-mono text-xs text-interactive">npm run tauri dev</code> from the repo root.
          </p>
        </Card>
      </div>
    );
  }

  return (
    <div className="flex h-full overflow-auto workspace-bg-dashboard animate-fade-in">
      <div className="mx-auto grid w-full max-w-5xl gap-10 px-6 py-12 lg:grid-cols-2 lg:items-start">
        <div className="stagger-1 animate-slide-up">
          <ProductBrand
            size="md"
            showTagline
            tagline="AI-native mainframe intelligence"
            className="!items-start"
          />
          <p className="mt-6 max-w-md text-sm leading-relaxed text-cx-muted">
            Make a 40-year COBOL estate legible in minutes — dependency risk, program briefs, and AI that reads the graph.
          </p>
          <ul className="mt-6 space-y-3">
            {CAPABILITIES.map((cap) => (
              <li key={cap} className="flex items-start gap-2.5 text-sm text-cx-text/90">
                <CheckCircle2 size={16} className="mt-0.5 shrink-0 text-interactive" />
                {cap}
              </li>
            ))}
          </ul>
          <div className="mt-6">
            <StatusChip
              status={backendReady ? "connected" : "offline"}
              label={backendReady ? "Services ready" : "Connecting…"}
              size="md"
            />
          </div>
        </div>

        <div className="space-y-6 stagger-2 animate-slide-up">
          <Card padding="lg" elevated className="border-interactive/20">
            <h2 className="text-sm font-semibold tracking-tight text-cx-text">Try CardDemo</h2>
            <p className="mt-1 text-xs text-cx-muted">
              AWS open-source mainframe sample — indexed estate with COBOL, JCL, and dependency graph.
            </p>
            <Button
              onClick={handleOpenCardDemo}
              disabled={loading}
              className="mt-4 w-full gap-2"
              size="lg"
            >
              {loading ? <Loader2 className="animate-spin" size={18} /> : <Play size={18} />}
              Open CardDemo sample
            </Button>
            {status && (
              <p className="mt-3 text-sm text-interactive animate-pulse-soft">{status}</p>
            )}
            {error && <p className="mt-3 text-sm text-cx-danger">{error}</p>}
          </Card>

          <Card padding="lg" elevated>
            <h2 className="text-sm font-semibold tracking-tight text-cx-text">Open your estate</h2>
            <p className="mt-1 text-xs text-cx-muted">Point Reliq at a COBOL or JCL codebase folder.</p>
            <div className="mt-4 flex gap-2">
              <input
                ref={pathRef}
                value={pathInput}
                onChange={(e) => {
                  setPathInput(e.target.value);
                  setError("");
                }}
                onKeyDown={(e) => e.key === "Enter" && handleOpen()}
                placeholder="Path to COBOL/JCL codebase"
                className="input-premium flex-1 font-mono text-sm"
              />
              <Button variant="secondary" onClick={handleOpen} disabled={loading} className="min-w-[88px]">
                {loading ? <Loader2 className="animate-spin" size={18} /> : "Open"}
              </Button>
              <Button variant="secondary" onClick={handleBrowse} disabled={loading}>
                <FolderOpen size={18} />
              </Button>
            </div>

            <div className="mt-4 flex flex-wrap gap-2 border-t border-overlay pt-4">
              {sampleRecent && (
                <Button
                  variant="ghost"
                  size="sm"
                  disabled={loading}
                  onClick={() => openProject(sampleRecent.rootPath, sampleRecent.name)}
                >
                  Open {sampleRecent.name}
                </Button>
              )}
            </div>
          </Card>

          {recent.length > 0 && (
            <div>
              <div className="mb-3 flex items-center gap-2 text-[11px] font-semibold uppercase tracking-wider text-cx-muted">
                <Clock size={14} /> Recent Workspaces
              </div>
              <ul className="space-y-2">
                {recent.map((r) => (
                  <li key={r.projectId}>
                    <Card hover padding="sm" className="cursor-pointer" onClick={() => openProject(r.rootPath, r.name)}>
                      <div className="flex items-center justify-between gap-3">
                        <div className="min-w-0">
                          <div className="font-medium text-cx-text">{r.name}</div>
                          <div className="truncate font-mono text-xs text-cx-muted">{r.rootPath}</div>
                        </div>
                        <span className="shrink-0 text-[10px] text-cx-muted">
                          {new Date(r.openedAt).toLocaleDateString()}
                        </span>
                      </div>
                    </Card>
                  </li>
                ))}
              </ul>
              <Button variant="ghost" size="sm" onClick={loadRecent} className="mt-2">
                Refresh list
              </Button>
            </div>
          )}
        </div>
      </div>

      <p className="fixed bottom-4 left-1/2 flex -translate-x-1/2 items-center gap-2 text-xs text-cx-muted">
        <Sparkles size={14} className="text-interactive/80" />
        Powered by deterministic analysis + Graph RAG
      </p>
    </div>
  );
}
