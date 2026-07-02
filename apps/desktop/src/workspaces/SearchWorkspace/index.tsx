import { useMutation, useQuery } from "@tanstack/react-query";

import { Loader2, Search, Sparkles } from "lucide-react";

import { useEffect, useRef, useState } from "react";

import { api, ApiError } from "@/api/client";

import { ShellPanels } from "@/design-system/ShellPanels";

import { AICard } from "@/design-system/AICard";

import { Button } from "@/design-system/Button";

import { Card } from "@/design-system/Card";

import { SectionLabel } from "@/design-system/SectionLabel";

import { cn } from "@/lib/utils";
import { ragModeLabel } from "@/lib/ragMode";

import { useWorkspaceStore } from "@/stores/workspaceStore";

import { openEntityInEditor } from "@/lib/workspaceActions";



const FILTER_MAP: Record<string, string> = {
  Programs: "program",
  Copybooks: "copybook",
  JCL: "jcl",
  "Business Rules": "business_rule",
};

const HINT_QUERIES = ["interest calculation", "eligibility rules"];



export function SearchWorkspace() {
  const projectId = useWorkspaceStore((s) => s.projectId)!;
  const openFile = useWorkspaceStore((s) => s.openFile);
  const setGraphCenter = useWorkspaceStore((s) => s.setGraphCenter);
  const setActiveWorkspace = useWorkspaceStore((s) => s.setActiveWorkspace);
  const prefilledSearchQuery = useWorkspaceStore((s) => s.prefilledSearchQuery);
  const setPrefilledSearchQuery = useWorkspaceStore((s) => s.setPrefilledSearchQuery);
  const estateBuilding = useWorkspaceStore((s) => s.estateBuilding);
  const estateReady = useWorkspaceStore((s) => s.estateReady);

  const [query, setQuery] = useState("");
  const [mode, setMode] = useState<"business" | "files">("business");
  const [activeFilters, setActiveFilters] = useState<string[]>([]);
  const wasBuildingRef = useRef(false);

  const { data: health } = useQuery({
    queryKey: ["health"],
    queryFn: () => api.health(),
  });

  const { data: inventory } = useQuery({
    queryKey: ["knowledge-inventory", projectId],
    queryFn: () => api.knowledgeInventory(projectId),
    enabled: !!projectId,
  });

  const { data: ragStatus } = useQuery({
    queryKey: ["rag-status", projectId],
    queryFn: () => api.ragStatus(projectId),
    enabled: !!projectId,
  });

  const { data: tree } = useQuery({
    queryKey: ["tree", projectId],
    queryFn: () => api.tree(projectId),
    enabled: !!projectId,
  });

  const mutation = useMutation({
    mutationFn: (q: string) => api.searchBusinessLogic(projectId, q),
  });

  useEffect(() => {
    if (!prefilledSearchQuery) return;
    const term = prefilledSearchQuery;
    setQuery(term);
    setMode("business");
    setPrefilledSearchQuery(null);
    mutation.mutate(term);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [prefilledSearchQuery, setPrefilledSearchQuery]);

  useEffect(() => {
    if (wasBuildingRef.current && !estateBuilding && estateReady && query.trim()) {
      mutation.mutate(query.trim());
    }
    wasBuildingRef.current = estateBuilding;
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [estateBuilding, estateReady, query]);

  function runBusinessSearch(q?: string) {
    const term = (q ?? query).trim();
    if (!term || mutation.isPending) return;
    mutation.mutate(term);
  }

  const fileResults = (tree?.groups.flatMap((g) => g.files.map((f) => ({ ...f, ext: g.ext }))) ?? [])
    .filter((f) => !query || f.name.toLowerCase().includes(query.toLowerCase()))
    .slice(0, 30);

  const rawBusinessResults = (mutation.data?.results as Record<string, unknown>[]) ?? [];
  const businessResults = rawBusinessResults.filter((r) => {
    if (!activeFilters.length) return true;
    const kind = String(r.kind ?? r.entity_kind ?? "program").toLowerCase();
    return activeFilters.some((f) => kind.includes(FILTER_MAP[f] ?? f.toLowerCase()));
  });

  const hiddenByFilters = rawBusinessResults.length - businessResults.length;
  const warnings = (mutation.data?.warnings as string[]) ?? [];
  const avgConfidence = rawBusinessResults.length
    ? Math.round(
        (rawBusinessResults.reduce((sum, r) => sum + Number(r.confidence ?? 0), 0) / rawBusinessResults.length) * 100,
      )
    : undefined;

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
    useWorkspaceStore.getState().setSelectedEntity({
      kind,
      name: program.replace(/\.[^.]+$/, "").toUpperCase(),
    });
    setActiveWorkspace("program");
  }

  function citationForResult(r: Record<string, unknown>): string | null {
    const evidence = r.evidence as { location?: string; line?: number }[] | undefined;
    const loc = evidence?.[0]?.location;
    if (loc) return loc;
    const line = evidence?.[0]?.line;
    const prog = String(r.program ?? "");
    if (line && prog) return `${prog}:${line}`;
    return null;
  }

  function openCitation(r: Record<string, unknown>) {
    const evidence = r.evidence as { location?: string }[] | undefined;
    const loc = evidence?.[0]?.location ?? "";
    const fileMatch = loc.match(/^(.+\.(?:cbl|cpy|jcl|CBL|CPY|JCL)):(\d+)$/i);
    if (fileMatch) {
      const path = fileMatch[1];
      const name = path.split(/[/\\]/).pop() ?? path;
      const ext = name.includes(".") ? name.split(".").pop()! : "cbl";
      openFile({ path, name, ext });
      return;
    }
    openBusinessResult(r);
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
            mode === m ? "bg-overlay-muted text-cx-text border border-overlay-strong" : "text-cx-muted hover:bg-overlay-hover",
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
            onKeyDown={(e) => e.key === "Enter" && mode === "business" && runBusinessSearch()}
            placeholder={mode === "business" ? "Search business logic, rules, programs…" : "Filter files…"}
            className="w-full rounded-2xl border border-overlay-strong bg-surface-card py-4 pl-14 pr-4 text-base shadow-elevation-2 outline-none transition-all focus:border-interactive/40 placeholder:text-cx-muted/50"
          />
        </div>
        {mode === "business" && estateBuilding && (
          <div className="mb-4 rounded-xl border border-interactive/20 bg-interactive-muted px-4 py-2.5 text-xs text-interactive">
            Estate indexing in progress — results may be incomplete until indexing finishes.
          </div>
        )}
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
                    ? "border-overlay-strong bg-overlay-muted text-cx-text"
                    : "border-overlay-strong bg-overlay-subtle text-cx-muted hover:border-overlay-strong hover:text-cx-text",
                )}
              >
                {f}
              </button>
            ))}
          </div>
        )}
        {mode === "business" && (
          <div className="mb-6 flex justify-center">
            <Button
              onClick={() => runBusinessSearch()}
              disabled={mutation.isPending || !query.trim()}
              size="lg"
            >
              {mutation.isPending ? <Loader2 className="animate-spin" size={18} /> : "Search Estate"}
            </Button>
          </div>
        )}
      </div>
      <div className="w-full max-w-2xl flex-1 overflow-auto space-y-2">
        {mode === "business" ? (
          <>
            {mutation.isPending && (
              <div className="flex items-center justify-center gap-2 py-8 text-sm text-cx-muted">
                <Loader2 className="animate-spin" size={16} />
                Searching estate…
              </div>
            )}
            {mutation.error && (
              <div className="rounded-xl border border-cx-danger/30 bg-cx-danger/10 px-4 py-3 text-sm text-cx-danger">
                {mutation.error instanceof ApiError ? mutation.error.message : "Search failed. Try again."}
              </div>
            )}
            {!mutation.isPending && warnings.length > 0 && (
              <div className="rounded-xl border border-cx-warning/20 bg-cx-warning/5 px-4 py-2 text-xs text-cx-muted">
                {warnings.join(" · ")}
              </div>
            )}
            {!mutation.isPending && hiddenByFilters > 0 && (
              <div className="flex items-center justify-between rounded-xl border border-overlay bg-overlay-subtle px-4 py-2 text-xs text-cx-muted">
                <span>{hiddenByFilters} result{hiddenByFilters === 1 ? "" : "s"} hidden by filters</span>
                <button type="button" className="text-interactive hover:underline" onClick={() => setActiveFilters([])}>
                  Clear filters
                </button>
              </div>
            )}
            {!mutation.isPending && mutation.isSuccess && businessResults.length === 0 && (
              <p className="py-8 text-center text-sm text-cx-muted">
                No results for &quot;{query.trim()}&quot;
                {rawBusinessResults.length > 0 ? " with current filters" : ""}.
              </p>
            )}
            {businessResults.map((r, i) => {
              const citation = citationForResult(r);
              return (
              <Card
                key={i}
                hover
                padding="md"
                className="animate-slide-up cursor-pointer"
                onClick={() => openCitation(r)}
              >
                <p className="font-mono font-medium text-cx-text">{String(r.program ?? r.business_rule ?? "—")}</p>
                <p className="mt-1 text-xs text-cx-muted">
                  Score: {String(r.score)} · {String(r.kind ?? r.entity_kind ?? "program")}
                  {r.match_stage ? ` · ${String(r.match_stage)}` : ""}
                </p>
                {citation && (
                  <p className="mt-1 font-mono text-[10px] text-interactive">{citation}</p>
                )}
              </Card>
            );
            })}
          </>
        ) : fileResults.length === 0 ? (
          <p className="py-8 text-center text-sm text-cx-muted">
            {query.trim() ? `No files matching "${query.trim()}"` : "Type to filter files in the project tree."}
          </p>
        ) : (
          fileResults.map((f) => (
            <Card
              key={f.path}
              hover
              padding="sm"
              className="cursor-pointer"
              onClick={() => openFile({ path: f.path, name: f.name, ext: f.ext })}
            >
              <p className="font-mono text-sm text-cx-text">{f.name}</p>
            </Card>
          ))
        )}
      </div>
    </div>
  );

  const vectorIndexBuilt = Boolean((inventory as { vector_index_built?: boolean })?.vector_index_built);
  const ragLabel = ragModeLabel(health, ragStatus);
  const searchTools =
    health?.ai_configured && health?.embeddings_available && vectorIndexBuilt
      ? ["embeddings", "graph-rag"]
      : vectorIndexBuilt || health?.rag_modes?.vector_lexical
        ? ["graph-rag", "lexical"]
        : ["graph-rag"];

  const right = (
    <div className="p-4 space-y-3">
      <SectionLabel>Search Intelligence</SectionLabel>
      <AICard
        title={ragLabel}
        subtitle={
          health?.ai_configured
            ? "Lexical, graph, and semantic vector matching"
            : vectorIndexBuilt
              ? "Graph + lexical vector matching on cached index"
              : "Graph and business-logic matching — add embeddings for semantic search"
        }
        confidence={avgConfidence}
        tools={searchTools}
      >
        <p className="text-xs text-cx-muted">
          Lexical, graph, and semantic IR matching across business rules, programs, and estate entities.
        </p>
      </AICard>
      <div className="rounded-xl border border-overlay bg-overlay-subtle p-3 space-y-2">
        <div className="flex items-center gap-2 text-xs text-cx-muted">
          <Sparkles size={12} className="text-interactive" />
          Try:
        </div>
        <div className="flex flex-wrap gap-2">
          {HINT_QUERIES.map((hint) => (
            <button
              key={hint}
              type="button"
              onClick={() => {
                setQuery(hint);
                setMode("business");
                runBusinessSearch(hint);
              }}
              className="rounded-full border border-overlay-strong bg-overlay-subtle px-2.5 py-1 text-[11px] text-cx-muted transition-colors hover:border-interactive/30 hover:text-cx-text"
            >
              {hint}
            </button>
          ))}
        </div>
      </div>
    </div>
  );

  return <ShellPanels left={left} center={center} right={right} background="investigation" rightOpen />;
}
