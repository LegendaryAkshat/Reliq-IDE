import { useState } from "react";

import { useQueryClient } from "@tanstack/react-query";

import { Check, Loader2 } from "lucide-react";

import { api } from "@/api/client";

import { ShellPanels } from "@/design-system/ShellPanels";

import { AICard } from "@/design-system/AICard";

import { Button } from "@/design-system/Button";

import { Card } from "@/design-system/Card";

import { useWorkspaceStore } from "@/stores/workspaceStore";

import { SectionLabel } from "@/design-system/SectionLabel";

import { cn } from "@/lib/utils";

import { showToast } from "@/lib/toast";

const STEPS = ["Select Program", "Compile Options", "Submit Job", "Estate Refresh"];

const COMPILE_PROFILES = [
  { id: "cobol", label: "COBOL — Enterprise COBOL 6.3", description: "Compile COBOL source to object code" },
  { id: "jcl", label: "JCL — Batch submit", description: "Submit existing JCL job" },
] as const;

export function CompileWizardWorkspace() {

  const projectId = useWorkspaceStore((s) => s.projectId)!;

  const activeTab = useWorkspaceStore((s) => s.openTabs.find((t) => t.path === s.activeTabPath));

  const setActiveWorkspace = useWorkspaceStore((s) => s.setActiveWorkspace);

  const setSelectedJobId = useWorkspaceStore((s) => s.setSelectedJobId);

  const [step, setStep] = useState(0);

  const [busy, setBusy] = useState(false);

  const [done, setDone] = useState(false);

  const [compileProfile, setCompileProfile] = useState("cobol");
  const [submittedJobId, setSubmittedJobId] = useState<string | null>(null);
  const [statusMessage, setStatusMessage] = useState("");

  const qc = useQueryClient();


  const programName = activeTab?.name?.replace(/\.[^.]+$/, "").toUpperCase() ?? "PROGRAM";


  async function runSubmit() {

    setBusy(true);

    try {

      const submit = await api.jobsSubmit(programName);

      setSubmittedJobId(submit.job_id);

      setStatusMessage(`Job ${submit.job_id} submitted.`);

      await api.reindex(projectId);

      await api.estateBuild(projectId, true);

      qc.invalidateQueries({ queryKey: ["tree", projectId] });

      qc.invalidateQueries({ queryKey: ["dashboard", projectId] });

      qc.invalidateQueries({ queryKey: ["jobs", projectId] });

      setDone(true);

      setStep(3);

      showToast(`Compile job ${submit.job_id} queued`, "success");

    } catch (e) {

      showToast(e instanceof Error ? e.message : "Submit failed", "error");

    } finally {

      setBusy(false);

    }

  }


  const center = (

    <div className="flex h-full flex-col items-center justify-center p-8 animate-fade-in">

      <h1 className="text-xl font-semibold tracking-tight mb-10">Compile & Deploy Center</h1>

      <div className="mb-10 flex items-center gap-0">

        {STEPS.map((s, i) => (

          <div key={s} className="flex items-center">

            <div className="flex flex-col items-center">

              <div className={cn(

                "flex h-10 w-10 items-center justify-center rounded-full text-xs font-bold transition-all",

                i < step || done ? "bg-primary text-primary-on" : i === step ? "bg-interactive-muted text-interactive ring-2 ring-interactive/50" : "bg-overlay-subtle text-cx-muted border border-overlay-strong",

              )}>

                {i < step || done ? <Check size={16} /> : i + 1}

              </div>

              <span className="mt-2 hidden text-[10px] font-medium text-cx-muted md:block">{s}</span>

            </div>

            {i < STEPS.length - 1 && (

              <div className={cn("mx-3 h-0.5 w-12 md:w-20", i < step ? "bg-overlay-muted" : "bg-overlay-muted")} />

            )}

          </div>

        ))}

      </div>

      <Card padding="lg" className="w-full max-w-md">

        {step === 0 && (

          <>
            <p className="text-sm text-cx-muted mb-4">Program: <span className="font-mono text-cx-text">{activeTab?.name ?? "No file selected"}</span></p>
            <Button onClick={() => setStep(1)} className="w-full" size="lg" disabled={!activeTab}>Continue</Button>
          </>

        )}

        {step === 1 && (
          <>
            <label className="text-[11px] font-semibold uppercase tracking-wider text-cx-muted">Compile profile</label>
            <div className="space-y-2 mt-2 mb-4">
              {COMPILE_PROFILES.map((profile) => (
                <label key={profile.id} className="flex items-center gap-3 cursor-pointer p-3 rounded-lg border transition-colors hover:bg-overlay-subtle">
                  <input
                    type="radio"
                    name="compileProfile"
                    value={profile.id}
                    checked={compileProfile === profile.id}
                    onChange={() => setCompileProfile(profile.id)}
                    className="h-4 w-4 rounded border-overlay-strong bg-overlay-subtle accent-interactive"
                  />
                  <div>
                    <div className="font-medium text-cx-text">{profile.label}</div>
                    <div className="text-xs text-cx-muted">{profile.description}</div>
                  </div>
                </label>
              ))}
            </div>
            <Button onClick={() => setStep(2)} className="w-full" size="lg">Next</Button>
          </>
        )}

        {step === 2 && (
          <>
            <p className="text-sm text-cx-muted mb-2">Submit compile JCL via jobs API, then refresh the estate index.</p>
            {statusMessage && <p className="text-xs text-interactive mb-3">{statusMessage}</p>}
            <Button onClick={runSubmit} disabled={busy} className="w-full" size="lg">
              {busy ? <><Loader2 className="animate-spin" size={16} /> Submitting…</> : "Submit compile job"}
            </Button>
          </>
        )}

        {step === 3 && done && (
          <div className="space-y-3 text-sm">
            <p className="text-cx-success flex items-center gap-2"><Check size={16} /> Job submitted and estate index refreshed.</p>
            {submittedJobId && (
              <Button variant="secondary" size="sm" onClick={() => { setSelectedJobId(submittedJobId); setActiveWorkspace("jobs"); }}>
                Open {submittedJobId} in Job Explorer
              </Button>
            )}
          </div>
        )}

      </Card>

    </div>

  );


  const right = (

    <div className="p-4">

      <SectionLabel className="mb-3">Deploy Assistant</SectionLabel>

      <AICard title="Build Guide" confidence={84} tools={["jobs-api"]}>

        Step 3 submits a compile job through the jobs API, then reindexes so dependency and program intelligence reflect the latest sources.

      </AICard>

    </div>

  );


  return <ShellPanels left={<div className="p-4 text-[11px] font-semibold uppercase tracking-wider text-cx-muted">Compile Wizard</div>} center={center} right={right} background="editor" rightOpen />;

}