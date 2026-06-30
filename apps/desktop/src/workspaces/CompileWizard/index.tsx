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



const STEPS = ["Select Program", "Compile Options", "Submit Job", "Complete"];



export function CompileWizardWorkspace() {

  const projectId = useWorkspaceStore((s) => s.projectId)!;

  const activeTab = useWorkspaceStore((s) => s.openTabs.find((t) => t.path === s.activeTabPath));

  const [step, setStep] = useState(0);
  const [busy, setBusy] = useState(false);
  const [done, setDone] = useState(false);
  const [compileProfile, setCompileProfile] = useState("cobol");
  const qc = useQueryClient();



  async function runCompile() {

    setBusy(true);

    try {

      await api.reindex(projectId);

      await api.estateBuild(projectId, true);

      qc.invalidateQueries({ queryKey: ["tree", projectId] });

      qc.invalidateQueries({ queryKey: ["dashboard", projectId] });

      setDone(true);

      setStep(3);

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

            <Button onClick={() => setStep(1)} className="w-full" size="lg">Continue</Button>

          </>

        )}

        {step === 1 && (

          <>

            <label className="text-[11px] font-semibold uppercase tracking-wider text-cx-muted">Compile profile</label>

            <select className="select-premium mt-2 mb-4" value={compileProfile} onChange={(e) => setCompileProfile(e.target.value)}>
              <option value="cobol">COBOL — Enterprise COBOL 6.3</option>
              <option value="jcl">JCL — Batch submit</option>
            </select>
            <p className="text-xs text-cx-muted mb-4">Profile: {compileProfile === "jcl" ? "JCL batch submit" : "COBOL compile"}</p>

            <Button onClick={() => setStep(2)} className="w-full" size="lg">Next</Button>

          </>

        )}

        {step === 2 && (

          <>

            <p className="text-sm text-cx-muted mb-4">Re-index estate and rebuild knowledge graph after compile.</p>

            <Button onClick={runCompile} disabled={busy} className="w-full" size="lg">

              {busy ? <><Loader2 className="animate-spin" size={16} /> Building…</> : "Run Build"}

            </Button>

          </>

        )}

        {step === 3 && done && (

          <p className="text-sm text-cx-success flex items-center gap-2"><Check size={16} /> Build complete. Estate knowledge graph updated.</p>

        )}

      </Card>

    </div>

  );



  const right = (

    <div className="p-4">

      <SectionLabel className="mb-3">Deploy Assistant</SectionLabel>

      <AICard title="Build Guide" confidence={84}>

        Local-first compile wizard triggers reindex and estate rebuild. Hopper deploy integration coming soon.

      </AICard>

    </div>

  );



  return <ShellPanels left={<div className="p-4 text-[11px] font-semibold uppercase tracking-wider text-cx-muted">Compile Wizard</div>} center={center} right={right} background="editor" rightOpen />;

}


