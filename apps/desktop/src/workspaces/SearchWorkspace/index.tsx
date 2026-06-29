import { useMutation, useQuery } from "@tanstack/react-query";

import { Loader2, Search, Sparkles } from "lucide-react";

import { useEffect, useState } from "react";

import { api } from "@/api/client";

import { ShellPanels } from "@/design-system/ShellPanels";

import { AICard } from "@/design-system/AICard";

import { Button } from "@/design-system/Button";

import { Card } from "@/design-system/Card";

import { SectionLabel } from "@/design-system/SectionLabel";

import { cn } from "@/lib/utils";

import { useWorkspaceStore } from "@/stores/workspaceStore";

import { openEntityInEditor } from "@/lib/workspaceActions";



const FILTER_MAP: Record<string, string> = {
  Programs: "program",
  Copybooks: "copybook",
  JCL: "jcl",
  "Business Rules": "business_rule",
};



export function SearchWorkspace() {
  const projectId = useWorkspaceStore((s) => s.projectId)!;
  const openFile = useWorkspaceStore((s) => s.openFile);
  const setGraphCenter = useWorkspaceStore((s) => s.setGraphCenter);
  const setActiveWorkspace = useWorkspaceStore((s) => s.setActiveWorkspace);
  const prefilledSearchQuery = useWorkspaceStore((s) => s.prefilledSearchQuery);
  const setPrefilledSearchQuery = useWorkspaceStore((s) => s.setPrefilledSearchQuery);

  const [query, setQuery] = useState("");
  const [mode, setMode] = useState<"business" | "files">("business");
  const [activeFilters, setActiveFilters] = useState<string[]>([]);

  useEffect(() => {
    if (prefilledSearchQuery) {
      setQuery(prefilledSearchQuery);
      setMode("business");
      setPrefilledSearchQuery(null);
    }
  }, [prefilledSearchQuery, setPrefilledSearchQuery]);

  const { data: tree } = useQuery({
    queryKey: ["tree", projectId],
    queryFn: () => api.tree(projectId),
    enabled: !!projectId,
  });

  const mutation = useMutation({
    mutationFn: (q: string) => api.searchBusinessLogic(projectId, q),
  });

  const fileResults = (tree?.groups.flatMap((g) => g.files.map((f) => ({ ...f, ext: g.ext }))) ?? [])
    .filter((f) => !query || f.name.toLowerCase().includes(query.toLowerCase()))
    .slice(0, 30);

  const rawBusinessResults = (mutation.data?.results as Record<string, unknown>[]) ?? [];
  const businessResults = rawBusinessResults.filter((r) => {
    if (!activeFilters.length) return true;
    const kind = String(r.kind ?? r.entity_kind ?? "program").toLowerCase();
    return activeFilters.some((f) => kind.includes(FILTER_MAP[f] ?? f.toLowerCase()));
  });

  function toggleFilter(filter: string) {
    setActiveFilters((prev) =>
      prev.includes(filter) ? prev.filter((f) => f !== filter) : [...prev, filter],
    );
  }

  function openBusinessResult(r: Record<string, unknown>) {
    const program = String(r.program ?? r.business_rule ?? r.name ?? "");
    const kind = String(r.kind ?? r.entity_kind ?? "program");
    if (openEntityInEditor(tree?.groups, program, kind, openFile)) return;
    setGraphCenter({ kind, name: program.replace(/\.[^.]+$/, "").toUpperCase() });
    setActiveWorkspace("program");
  }

  const filters = ["Programs", "Copybooks", "JCL", "Business Rules"];

  const left = (
    <div className="p-4 space-y-4">
      <h2 className="text-[11px] font-semibold uppercase tracking-wider text-cx-muted">Search Mode</h2>
      {(["business", "files"] as const).map((m) => (
        <button
          key={m}
          type="button"
          onClick={() => setMode(m)}
          className={cn(
            "block w-full rounded-lg px-3 py-2 text-left text-xs capitalize transition-colors",
            mode === m ? "bg-white/[0.06] text-cx-text border border-white/20" : "text-cx-muted hover:bg-white/[0.04]",
          )}
        >
          {m} search
        </button>
      ))}
    </div>
  );

  const center = (
    <div className="flex h-full flex-col items-center p-8">
      <div className="w-full max-w-2xl animate-slide-up">
        <div className="relative mb-8">
          <Search className="absolute left-5 top-1/2 -translate-y-1/2 text-cx-muted" size={20} />
          <input
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            onKeyDown={(e) => e.key === "Enter" && mode === "business" && query && mutation.mutate(query)}
            placeholder={mode === "business" ? "Search business logic, rules, programs…" : "Filter files…"}
            className="w-full rounded-2xl border border-white/10 bg-surface-card py-4 pl-14 pr-4 text-base shadow-elevation-2 outline-none transition-all focus:border-interactive/40 placeholder:text-cx-muted/50"
          />
        </div>
        {mode === "business" && (
          <div className="mb-6 flex flex-wrap justify-center gap-2">
            {filters.map((f) => (
              <button
                key={f}
                type="button"
                onClick={() => toggleFilter(f)}
                className={cn(
                  "rounded-full border px-3 py-1 text-xs transition-colors",
                  activeFilters.includes(f)
                    ? "border-white/20 bg-white/[0.06] text-cx-text"
                    : "border-white/10 bg-white/[0.03] text-cx-muted hover:border-white/15 hover:text-cx-text",
                )}
              >
                {f}
              </button>
            ))}
          </div>
        )}
        {mode === "business" && (
          <div className="mb-6 flex justify-center">
            <Button onClick={() => query && mutation.mutate(query)} disabled={mutation.isPending} size="lg">
              {mutation.isPending ? <Loader2 className="animate-spin" size={18} /> : "Search Estate"}
            </Button>
          </div>
        )}
      </div>
      <div className="w-full max-w-2xl flex-1 overflow-auto space-y-2">
        {mode === "business" ? (
          businessResults.map((r, i) => (
            <Card key={i} hover padding="md" className="animate-slide-up cursor-pointer" onClick={() => openBusinessResult(r)}>
              <button type="button" className="w-full text-left" onClick={() => openBusinessResult(r)}>
                <p className="font-mono font-medium text-cx-text">{String(r.program ?? r.business_rule ?? "—")}</p>
                <p className="mt-1 text-xs text-cx-muted">Score: {String(r.score)} · {String(r.kind ?? r.entity_kind ?? "program")}</p>
              </button>
            </Card>
          ))
        ) : (
          fileResults.map((f) => (
            <Card key={f.path} hover padding="sm" className="cursor-pointer" onClick={() => openFile({ path: f.path, name: f.name, ext: f.ext })}>
              <button type="button" className="w-full text-left font-mono text-sm" onClick={() => openFile({ path: f.path, name: f.name, ext: f.ext })}>
                {f.name}
              </button>
            </Card>
          ))
        )}
      </div>
    </div>
  );

  const right = (
    <div className="p-4 space-y-3">
      <SectionLabel>Search Intelligence</SectionLabel>
      <AICard title="Semantic Search" confidence={88} tools={["embeddings", "graph-rag"]}>
        <p className="text-xs text-cx-muted">Semantic search across business rules, programs, and estate entities.</p>
      </AICard>
      <div className="rounded-xl border border-white/[0.04] bg-white/[0.02] p-3">
        <div className="flex items-center gap-2 text-xs text-cx-muted">
          <Sparkles size={12} className="text-interactive" />
          Try: &quot;interest calculation&quot; or &quot;eligibility rules&quot;
        </div>
      </div>
    </div>
  );

  return <ShellPanels left={left} center={center} right={right} background="investigation" rightOpen />;
}
