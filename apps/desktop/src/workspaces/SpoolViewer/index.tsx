import { useQuery } from "@tanstack/react-query";

import { FileText, Loader2 } from "lucide-react";

import { useState } from "react";

import { api } from "@/api/client";

import { ShellPanels } from "@/design-system/ShellPanels";

import { AICard } from "@/design-system/AICard";

import { BottomPanelTabs } from "@/shell/BottomPanel";

import { useWorkspaceStore } from "@/stores/workspaceStore";

import { SectionLabel } from "@/design-system/SectionLabel";

import { cn } from "@/lib/utils";



export function SpoolViewerWorkspace() {
  const projectId = useWorkspaceStore((s) => s.projectId)!;
  const jobId = useWorkspaceStore((s) => s.selectedJobId) ?? "PAYRUN042";
  const bottomTab = useWorkspaceStore((s) => s.bottomPanelTab);
  const setBottomTab = useWorkspaceStore((s) => s.setBottomPanelTab);
  const [selectedSectionId, setSelectedSectionId] = useState<string | null>(null);

  const { data, isLoading } = useQuery({
    queryKey: ["spool", projectId, jobId],
    queryFn: () => api.jobSpool(projectId, jobId),
    enabled: !!projectId && !!jobId,
  });

  const sections = data?.sections ?? [];
  const activeSection = sections.find((s) => s.id === selectedSectionId) ?? sections[0];
  const displayText = activeSection ? activeSection.lines.join("\n") : String(data?.full_text ?? "");
  const rcMatch = displayText.match(/RETURN CODE\s*=\s*(\d+)/i);
  const returnCode = rcMatch ? rcMatch[1] : "0";
  const spoolInsight = returnCode === "0"
    ? `Job ${jobId} completed with RC ${returnCode}. SYSOUT shows normal step completion.`
    : `Job ${jobId} ended with RC ${returnCode}. Review SYSOUT for abend details and DD allocation errors.`;

  const left = (
    <div className="p-4 text-xs">
      <h2 className="text-[11px] font-semibold uppercase tracking-wider text-cx-muted mb-3">Spool Files</h2>
      {sections.map((s: { id: string; title: string }) => (
        <button
          key={s.id}
          type="button"
          onClick={() => setSelectedSectionId(s.id)}
          className={cn(
            "mb-1.5 flex w-full items-center gap-2 rounded-lg border px-3 py-2 text-left transition-all",
            (selectedSectionId ?? sections[0]?.id) === s.id
              ? "border-overlay-strong bg-overlay-muted"
              : "border-overlay hover:border-overlay-strong hover:bg-overlay-hover",
          )}
        >
          <FileText size={13} className="text-cx-muted" />
          {s.title}
        </button>
      ))}
    </div>
  );

  const center = isLoading ? (
    <div className="flex h-full items-center justify-center"><Loader2 className="animate-spin text-cx-muted" /></div>
  ) : (
    <div className="h-full overflow-auto p-6 font-mono text-xs leading-relaxed whitespace-pre text-cx-success/90 workspace-bg-terminal">
      <div className="rounded-xl border border-overlay bg-log-panel p-4 shadow-elevation-2">
        {displayText}
      </div>
    </div>
  );

  const right = (
    <div className="p-4">
      <SectionLabel className="mb-3">Spool Intelligence</SectionLabel>
      <AICard title="Analysis" confidence={returnCode === "0" ? 88 : 72}>
        {spoolInsight}
      </AICard>
    </div>
  );

  const jesSection = sections.find((s) => s.id === "jes");
  const sysoutSection = sections.find((s) => s.id === "sysout");

  const bottom = (
    <BottomPanelTabs tabs={[{ id: "jes", label: "JES Output" }, { id: "sysout", label: "SYSOUT" }]} active={bottomTab} onChange={setBottomTab}>
      {bottomTab === "jes" && (
        <pre className="font-mono text-xs text-cx-muted whitespace-pre-wrap">{jesSection?.lines.join("\n") ?? "No JES output."}</pre>
      )}
      {bottomTab === "sysout" && (
        <pre className="font-mono text-xs text-cx-success/80 whitespace-pre-wrap">{sysoutSection?.lines.join("\n") ?? "No SYSOUT."}</pre>
      )}
    </BottomPanelTabs>
  );

  return <ShellPanels left={left} center={center} right={right} bottom={bottom} background="terminal" bottomOpen rightOpen />;
}
