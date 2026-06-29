import { useQuery } from "@tanstack/react-query";

import { Loader2 } from "lucide-react";

import { useEffect, useState } from "react";

import { api } from "@/api/client";

import { AICard } from "@/design-system/AICard";

import { ShellPanels } from "@/design-system/ShellPanels";

import { PanelSection } from "@/design-system/WorkspaceBackground";

import { StatusBadge } from "@/design-system/StatusBadge";

import { PageHeader } from "@/design-system/PageHeader";

import { Card } from "@/design-system/Card";

import { Button } from "@/design-system/Button";

import { EmptyState } from "@/design-system/EmptyState";

import { SectionLabel } from "@/design-system/SectionLabel";

import { GraphCanvasView } from "@/design-system/graph";
import type { DepthPreset } from "@/stores/graphStore";

import { BottomPanelTabs } from "@/shell/BottomPanel";

import { useWorkspaceStore } from "@/stores/workspaceStore";

import { programDocMarkdown, openEntityInEditor } from "@/lib/workspaceActions";

import { downloadText, showToast } from "@/lib/toast";

import { cn } from "@/lib/utils";



const NAV_SECTIONS = [

  { key: "programs", label: "COBOL Programs" },

  { key: "copybooks", label: "Copybooks" },

  { key: "jcl", label: "JCL" },

  { key: "cics", label: "CICS" },

  { key: "vsam", label: "VSAM" },

  { key: "db2", label: "DB2" },

];



export function ProgramExplorerWorkspace() {

  const projectId = useWorkspaceStore((s) => s.projectId)!;

  const selected = useWorkspaceStore((s) => s.selectedEntity);

  const setSelected = useWorkspaceStore((s) => s.setSelectedEntity);

  const setGraphCenter = useWorkspaceStore((s) => s.setGraphCenter);

  const bottomTab = useWorkspaceStore((s) => s.bottomPanelTab);

  const setBottomTab = useWorkspaceStore((s) => s.setBottomPanelTab);
  const setActiveWorkspace = useWorkspaceStore((s) => s.setActiveWorkspace);
  const setPrefilledSearchQuery = useWorkspaceStore((s) => s.setPrefilledSearchQuery);
  const openFile = useWorkspaceStore((s) => s.openFile);

  const [navSearch, setNavSearch] = useState("");



  const kind = selected?.kind ?? "program";

  const name = selected?.name ?? "";



  const { data: intel, isLoading } = useQuery({

    queryKey: ["program-intel", projectId, kind, name],

    queryFn: () => api.programIntelligence(projectId, kind, name),

    enabled: !!projectId && !!name,

  });



  const { data: entryProgram } = useQuery({

    queryKey: ["entry-program", projectId],

    queryFn: () => api.entryProgram(projectId),

    enabled: !!projectId && !selected,

    staleTime: 60_000,

  });

  const { data: tree } = useQuery({
    queryKey: ["tree", projectId],
    queryFn: () => api.tree(projectId),
    enabled: !!projectId,
  });



  useEffect(() => {

    if (selected || !entryProgram?.found || !entryProgram.program) return;

    const p = entryProgram.program;

    setSelected({ kind: p.kind, name: p.name, id: p.id });

    setGraphCenter({ kind: p.kind, name: p.name, id: p.id });

  }, [entryProgram, selected, setSelected, setGraphCenter]);



  const { data: subgraph } = useQuery({
    queryKey: ["subgraph-mini", projectId, kind, name],
    queryFn: () => api.dependencySubgraph(projectId, kind, name, 1),
    enabled: !!projectId && !!name,
  });

  function handleOpenRelated() {
    setGraphCenter({ kind, name, id: selected?.id });
    setActiveWorkspace("dependency");
  }

  function handleFindSimilar() {
    setPrefilledSearchQuery(String(intel?.business_purpose ?? name));
    setActiveWorkspace("search");
  }

  function handleGenerateDoc() {
    if (!name) return;
    downloadText(`${name}-documentation.md`, programDocMarkdown(name, intel as Record<string, unknown>));
    showToast("Documentation downloaded", "success");
  }

  function handleGraphSelect(_id: string, nodeKind: string, nodeName: string) {
    setSelected({ kind: nodeKind, name: nodeName });
    setGraphCenter({ kind: nodeKind, name: nodeName });
  }

  function handleOpenNode(_id: string, nodeKind: string, nodeName: string) {
    if (openEntityInEditor(tree?.groups, nodeName, nodeKind, openFile)) {
      setActiveWorkspace("editor");
      showToast(`Opened source for ${nodeName}`, "success");
    } else {
      showToast(`No source file found for ${nodeName}`, "warning");
    }
  }



  const left = (

    <div className="flex h-full flex-col">

      <div className="border-b border-white/[0.06] p-4">

        <h2 className="text-[11px] font-semibold uppercase tracking-wider text-cx-muted">Program Navigator</h2>

        <input value={navSearch} onChange={(e) => setNavSearch(e.target.value)} placeholder="Search…" className="input-premium mt-2 text-xs" />

      </div>

      <div className="flex-1 overflow-auto">

        {NAV_SECTIONS.map(({ key, label }) => {

          const items = ((intel?.navigator as Record<string, unknown[]>)?.[key] ?? []) as {

            id: string; name: string; kind: string; dependency_count: number; health: string;

          }[];

          const filtered = items.filter((i) => !navSearch || i.name.toLowerCase().includes(navSearch.toLowerCase()));

          if (!filtered.length && !intel) return null;

          return (

            <PanelSection key={key} title={label}>

              <ul className="space-y-0.5">

                {filtered.slice(0, 15).map((item) => (

                  <li key={item.id}>

                    <button

                      type="button"

                      onClick={() => {

                        setSelected({ kind: item.kind, name: item.name, id: item.id });

                        setGraphCenter({ kind: item.kind, name: item.name, id: item.id });

                      }}

                      className={cn(

                        "flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left text-xs font-mono transition-colors",

                        selected?.name === item.name ? "bg-white/[0.06] text-cx-text" : "hover:bg-white/[0.04]",

                      )}

                    >

                      <span className="truncate flex-1">{item.name}</span>

                      <span className="text-[10px] text-cx-muted">{item.dependency_count}</span>

                    </button>

                  </li>

                ))}

              </ul>

            </PanelSection>

          );

        })}

      </div>

    </div>

  );



  const center = !name ? (

    <EmptyState title="Select a program" description="Choose a program from the navigator to view intelligence" />

  ) : isLoading ? (

    <div className="flex h-full items-center justify-center"><Loader2 className="animate-spin text-cx-muted" /></div>

  ) : (

    <div className="flex h-full flex-col overflow-auto p-6 gap-5 animate-fade-in">

      <PageHeader

        title={name}

        subtitle={String(intel?.business_purpose ?? "")}

        breadcrumbs={["Application", "Subsystem", name]}

        actions={<StatusBadge status={intel?.risk === "high" ? "critical" : intel?.risk === "medium" ? "warning" : "healthy"} label={String(intel?.risk ?? "low")} />}

      />

      <Card padding="lg">

        <div className="grid grid-cols-2 gap-4 md:grid-cols-4 text-xs">

          {[

            { label: "Owner", value: String(intel?.owner ?? "—") },

            { label: "Modified", value: String(intel?.modified ?? "—").slice(0, 10) },

            { label: "Criticality", value: String(intel?.criticality ?? "—") },

            { label: "Dependencies", value: String(intel?.dependency_count ?? 0) },

          ].map(({ label, value }) => (

            <div key={label} className="rounded-lg border border-white/[0.04] bg-white/[0.02] p-3">

              <span className="text-[10px] font-semibold uppercase tracking-wider text-cx-muted">{label}</span>

              <div className="mt-1 font-medium text-cx-text">{value}</div>

            </div>

          ))}

        </div>

        <AICard title="AI Summary" confidence={91} className="mt-4" tools={["semantic"]}>

          <p className="text-xs">{String(intel?.ai_summary ?? "")}</p>

        </AICard>

      </Card>

      <Card padding="sm" className="h-72 overflow-hidden">

        <h3 className="px-3 py-2 text-[11px] font-semibold uppercase tracking-wider text-cx-muted">Architecture Map</h3>

        <div className="h-[calc(100%-36px)]">

          {subgraph && (
            <GraphCanvasView
              data={subgraph}
              depth={1 as DepthPreset}
              onDepthChange={() => {}}
              onSelect={handleGraphSelect}
              onOpenNode={handleOpenNode}
              compact
            />
          )}

        </div>

      </Card>

    </div>

  );



  const right = (

    <div className="flex h-full flex-col gap-3 overflow-auto p-4">

      <SectionLabel>Program Intelligence</SectionLabel>

      <AICard title="Business Explanation" confidence={89}>{String(intel?.business_purpose ?? "—")}</AICard>

      <AICard title="Technical Summary" confidence={85}>{String(intel?.ai_summary ?? "—")}</AICard>

      <AICard title="Risk Assessment" confidence={80}>

        Fan-in: {String(intel?.fan_in ?? 0)} · Fan-out: {String(intel?.fan_out ?? 0)} · Risk: {String(intel?.risk ?? "low")}

      </AICard>

      <div className="space-y-1.5 pt-2">
        <Button variant="secondary" size="sm" className="w-full justify-start" onClick={handleOpenRelated}>Open Related Programs</Button>
        <Button variant="secondary" size="sm" className="w-full justify-start" onClick={handleFindSimilar}>Find Similar Logic</Button>
        <Button variant="secondary" size="sm" className="w-full justify-start" onClick={handleGenerateDoc}>Generate Documentation</Button>
      </div>

    </div>

  );



  const bottom = (

    <BottomPanelTabs

      tabs={[

        { id: "references", label: "References" },

        { id: "hierarchy", label: "Call Hierarchy" },

        { id: "usedby", label: "Used By" },

        { id: "history", label: "Version History" },

        { id: "ai-notes", label: "AI Notes" },

      ]}

      active={bottomTab}

      onChange={setBottomTab}

    >

      {bottomTab === "references" && (

        <ul className="space-y-1 font-mono text-xs">

          {((intel?.impact as { dependencies?: { to_name: string; rel_type: string }[] })?.dependencies ?? []).map((d, i) => (

            <li key={i} className="rounded px-2 py-1 hover:bg-white/[0.03]">{d.rel_type} → {d.to_name}</li>

          ))}

        </ul>

      )}

      {bottomTab === "usedby" && (

        <ul className="space-y-1 font-mono text-xs">

          {((intel?.impact as { dependents?: { from_name: string; rel_type: string }[] })?.dependents ?? []).map((d, i) => (

            <li key={i} className="rounded px-2 py-1 hover:bg-white/[0.03]">{d.from_name} → {d.rel_type}</li>

          ))}

        </ul>

      )}

      {bottomTab === "hierarchy" && (
        <ul className="space-y-1 font-mono text-xs">
          {((intel?.impact as { dependencies?: { to_name: string; rel_type: string }[] })?.dependencies ?? []).map((d, i) => (
            <li key={i} className="rounded px-2 py-1 hover:bg-white/[0.03] pl-4">└ {d.rel_type} → {d.to_name}</li>
          ))}
          {!((intel?.impact as { dependencies?: unknown[] })?.dependencies ?? []).length && (
            <li className="text-cx-muted">No call hierarchy data.</li>
          )}
        </ul>
      )}
      {bottomTab === "history" && (
        <p className="font-mono text-xs text-cx-muted">
          Last modified: {String(intel?.modified ?? "—").slice(0, 10)} · Owner: {String(intel?.owner ?? "—")}
        </p>
      )}
      {bottomTab === "ai-notes" && <p className="text-xs text-cx-muted">{String(intel?.ai_summary ?? "")}</p>}
      {bottomTab !== "references" && bottomTab !== "usedby" && bottomTab !== "ai-notes" && bottomTab !== "hierarchy" && bottomTab !== "history" && (
        <p className="text-xs text-cx-muted">No data for {bottomTab}.</p>
      )}
    </BottomPanelTabs>
  );



  return (

    <ShellPanels left={left} center={center} right={right} bottom={bottom} background="investigation" bottomOpen rightOpen />

  );

}


