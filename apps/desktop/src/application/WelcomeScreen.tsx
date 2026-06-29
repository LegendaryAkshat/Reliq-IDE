import { useEffect, useRef, useState } from "react";

import { useNavigate } from "react-router-dom";

import { Clock, FolderOpen, Loader2, Plus, Sparkles } from "lucide-react";

import { api, waitForBackend } from "@/api/client";

import { pickFolder } from "@/lib/tauri";

import { useWorkspaceStore } from "@/stores/workspaceStore";

import { useSettingsStore } from "@/stores/settingsStore";

import { Button } from "@/design-system/Button";

import { Card } from "@/design-system/Card";

import { StatusChip } from "@/design-system/StatusChip";



export function WelcomeScreen() {

  const navigate = useNavigate();

  const setProject = useWorkspaceStore((s) => s.setProject);

  const setBackendReady = useWorkspaceStore((s) => s.setBackendReady);

  const backendReady = useWorkspaceStore((s) => s.backendReady);

  const recent = useWorkspaceStore((s) => s.recentWorkspaces);

  const loadRecent = useWorkspaceStore((s) => s.loadRecentWorkspaces);
  const autoBuildEstate = useSettingsStore((s) => s.autoBuildEstate);

  const [pathInput, setPathInput] = useState("");

  const [error, setError] = useState("");

  const [loading, setLoading] = useState(false);

  const [status, setStatus] = useState("");

  const [showCreate, setShowCreate] = useState(false);
  const [workspaceName, setWorkspaceName] = useState("");
  const pathRef = useRef<HTMLInputElement>(null);



  useEffect(() => {

    waitForBackend(15, 400).then(setBackendReady);

  }, [setBackendReady]);



  function resolvePath(): string {

    return pathInput.trim() || pathRef.current?.value.trim() || "";

  }



  async function openProject(rootPath: string, name?: string) {

    setError("");

    setStatus("");

    setLoading(true);

    try {

      setStatus("Connecting to backend…");

      const ok = await waitForBackend(20, 400);

      setBackendReady(ok);

      if (!ok) {

        setError("Backend not running. In another terminal run: python -m uvicorn api.server:app --host 127.0.0.1 --port 8787");

        return;

      }

      setStatus("Registering workspace…");

      const reg = await api.registerProject(rootPath, name);

      setProject(reg.project_id, reg.root_path, name || reg.name);
      navigate("/workspace", { replace: true });
      if (autoBuildEstate) {
        api.estateBuild(reg.project_id).catch(() => {});
      }

    } catch (e) {

      setError(e instanceof Error ? e.message : "Failed to open project");

    } finally {

      setLoading(false);

      setStatus("");

    }

  }



  async function handleBrowse() {
    const picked = await pickFolder();
    if (picked) await openProject(picked, workspaceName.trim() || undefined);
  }

  function handleOpen() {
    const path = resolvePath();
    if (!path) {
      setError("Enter a folder path first.");
      return;
    }
    void openProject(path, workspaceName.trim() || undefined);
  }



  return (

    <div className="flex h-full flex-col items-center justify-center gap-10 px-6 animate-fade-in workspace-bg-dashboard">

      <div className="text-center animate-slide-up">

        <div className="relative mx-auto mb-6 flex h-20 w-20 items-center justify-center">

          <div className="absolute inset-0 rounded-2xl bg-white/[0.04] blur-xl" />

          <div className="relative flex h-20 w-20 items-center justify-center rounded-2xl bg-white/[0.06] text-2xl font-bold text-cx-text ring-1 ring-white/10">

            LS

          </div>

        </div>

        <h1 className="text-3xl font-bold tracking-tight text-cx-text">Legacy Studio</h1>

        <p className="mt-3 max-w-lg text-sm leading-relaxed text-cx-muted">

          AI-native investigation workspace for COBOL estates — dependency graphs, job intelligence, and semantic program understanding.

        </p>

        <div className="mt-4 flex justify-center">

          <StatusChip status={backendReady ? "connected" : "offline"} label={backendReady ? "Backend connected" : "Backend offline"} size="md" />

        </div>

      </div>



      <Card className="w-full max-w-xl animate-slide-up" padding="lg" elevated>

        <div className="mb-4 flex items-center justify-between">

          <h2 className="text-sm font-semibold tracking-tight">Open Workspace</h2>

          <Button variant="ghost" size="sm" onClick={() => setShowCreate(!showCreate)}>

            <Plus size={14} /> Create

          </Button>

        </div>

        {showCreate && (
          <input
            value={workspaceName}
            onChange={(e) => setWorkspaceName(e.target.value)}
            placeholder="Workspace display name (optional)"
            className="input-premium mb-3"
          />
        )}

        <div className="flex gap-2">

          <input

            ref={pathRef}

            value={pathInput}

            onChange={(e) => { setPathInput(e.target.value); setError(""); }}

            onKeyDown={(e) => e.key === "Enter" && handleOpen()}

            placeholder="Path to COBOL/JCL codebase"

            className="input-premium flex-1 font-mono"

          />

          <Button onClick={handleOpen} disabled={loading} className="min-w-[88px]">

            {loading ? <Loader2 className="animate-spin" size={18} /> : "Open"}

          </Button>

          <Button variant="secondary" onClick={handleBrowse} disabled={loading}>

            <FolderOpen size={18} />

          </Button>

        </div>

        {status && <p className="mt-3 text-sm text-interactive animate-pulse-soft">{status}</p>}

        {error && <p className="mt-3 text-sm text-cx-danger">{error}</p>}

      </Card>



      {recent.length > 0 && (

        <div className="w-full max-w-xl animate-slide-up">

          <div className="mb-3 flex items-center gap-2 text-[11px] font-semibold uppercase tracking-wider text-cx-muted">

            <Clock size={14} /> Recent Workspaces

          </div>

          <ul className="space-y-2">

            {recent.map((r) => (

              <li key={r.projectId}>

                <Card hover padding="sm" className="cursor-pointer" onClick={() => openProject(r.rootPath, r.name)}>

                  <button type="button" className="flex w-full items-center justify-between text-left" onClick={() => openProject(r.rootPath, r.name)}>

                    <span className="font-medium text-cx-text">{r.name}</span>

                    <span className="truncate max-w-[220px] font-mono text-xs text-cx-muted">{r.rootPath}</span>

                  </button>

                </Card>

              </li>

            ))}

          </ul>

          <Button variant="ghost" size="sm" onClick={loadRecent} className="mt-2">

            Refresh list

          </Button>

        </div>

      )}



      <p className="flex items-center gap-2 text-xs text-cx-muted">

        <Sparkles size={14} className="text-cx-muted" />

        Powered by deterministic analysis + Graph RAG

      </p>

    </div>

  );

}


