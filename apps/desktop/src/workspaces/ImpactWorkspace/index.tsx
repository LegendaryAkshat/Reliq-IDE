import { useState } from "react";
import { useMutation, useQuery } from "@tanstack/react-query";
import { GitBranch, Loader2, Radar } from "lucide-react";
import { api } from "@/api/client";
import { PanelScrollArea } from "@/design-system/PanelScrollArea";
import { ShellPanels } from "@/design-system/ShellPanels";
import { AICard } from "@/design-system/AICard";
import { Card } from "@/design-system/Card";
import { PageHeader } from "@/design-system/PageHeader";
import { Button } from "@/design-system/Button";
import { SectionLabel } from "@/design-system/SectionLabel";
import { useWorkspaceStore } from "@/stores/workspaceStore";
import { cn } from "@/lib/utils";

const ENTITY_TYPES = [
  { value: "program", label: "Program" },
  { value: "copybook", label: "Copybook" },
  { value: "dataset", label: "Dataset" },
  { value: "table", label: "Table" },
  { value: "jcl_job", label: "JCL Job" },
] as const;

const TABS = [
  { id: "impact", label: "Impact" },
  { id: "lineage", label: "Dataset Lineage" },
  { id: "dead", label: "Dead Code" },
  { id: "clones", label: "Clones" },
] as const;

type TabId = (typeof TABS)[number]["id"];

interface AffectedArtifact {
  type?: string;
  name?: string;
  impact_score?: number;
  confidence_label?: string;
  reason?: string;
  depth?: number;
}

function CoverageBanner({ data }: { data: Record<string, unknown> | undefined }) {
  if (!data) return null;
  const truncated = Boolean(data.truncated);
  const note = String(data.coverage_note ?? "");
  const edges = data.edges_scanned != null ? Number(data.edges_scanned) : null;
  const entities = data.entities_considered != null ? Number(data.entities_considered) : null;
  const radius = data.radius != null ? Number(data.radius) : null;
  if (!note && edges == null && entities == null) return null;

  return (
    <div
      className={cn(
        "mb-4 rounded-md border px-3 py-2 text-xs",
        truncated
          ? "border-amber-500/40 bg-amber-500/10 text-amber-200"
          : "border-overlay bg-overlay-subtle text-cx-muted",
      )}
      role="status"
    >
      {truncated && <p className="font-semibold text-amber-100 mb-0.5">Results truncated</p>}
      {note && <p>{note}</p>}
      <p className="mt-1 font-mono text-[10px] opacity-80">
        {[
          edges != null ? `edges_scanned=${edges}` : null,
          entities != null ? `entities_considered=${entities}` : null,
          radius != null ? `radius=${radius}` : null,
          `truncated=${truncated}`,
        ]
          .filter(Boolean)
          .join(" · ")}
      </p>
    </div>
  );
}

export function ImpactWorkspace() {
  const projectId = useWorkspaceStore((s) => s.projectId)!;
  const estate = useQuery({
    queryKey: ["impact-estate-status", projectId],
    queryFn: () => api.estateStatus(projectId),
    enabled: Boolean(projectId),
    refetchInterval: 5000,
  });
  const setGraphCenter = useWorkspaceStore((s) => s.setGraphCenter);
  const setActiveWorkspace = useWorkspaceStore((s) => s.setActiveWorkspace);

  const estateStatus = estate.data;
  const indexStatus = estate.isError
    ? "Index status unavailable"
    : estateStatus?.build_error
      ? "Index build failed"
      : estateStatus?.building
        ? `Indexing estate (${estateStatus.progress_pct}%)`
        : estateStatus?.built
          ? `${estateStatus.entity_count.toLocaleString()} indexed entities`
          : estateStatus
            ? "Estate index has not been built"
            : "Checking estate index";

  const [tab, setTab] = useState<TabId>("impact");
  const [entityType, setEntityType] = useState<string>("program");
  const graphCenter = useWorkspaceStore((s) => s.graphCenter);
  const [name, setName] = useState(graphCenter?.kind === "program" ? graphCenter.name : "");
  const [radius, setRadius] = useState(3);
  const [fieldMode, setFieldMode] = useState(false);
  const [copybook, setCopybook] = useState("");
  const [field, setField] = useState("");
  const [dsn, setDsn] = useState("");

  const impactMutation = useMutation({
    mutationFn: async () => {
      if (fieldMode) {
        return api.fieldImpact(projectId, copybook.trim() || name.trim(), field.trim(), radius);
      }
      return api.impactAnalysis(projectId, entityType, name.trim(), radius);
    },
  });

  const lineageMutation = useMutation({
    mutationFn: () => api.datasetLineage(projectId, dsn.trim()),
  });

  const deadMutation = useMutation({
    mutationFn: () => api.analyzeDeadCode(projectId),
  });

  const clonesMutation = useMutation({
    mutationFn: () => api.analyzeClones(projectId),
  });

  const data = impactMutation.data as Record<string, unknown> | undefined;
  const affected = (data?.affected_artifacts as AffectedArtifact[]) ?? [];
  const summary = (data?.impact_summary as Record<string, number>) ?? {};
  const testRecs =
    (data?.test_recommendations as { kind?: string; name?: string; reason?: string }[]) ?? [];

  const lineageData = lineageMutation.data as Record<string, unknown> | undefined;
  const deadData = deadMutation.data as Record<string, unknown> | undefined;
  const clonesData = clonesMutation.data as Record<string, unknown> | undefined;

  const unusedPrograms = (deadData?.unused_programs as Record<string, unknown>[]) ?? [];
  const unusedCopybooks = (deadData?.unused_copybooks as Record<string, unknown>[]) ?? [];
  const cloneGroups = (clonesData?.clones as Record<string, unknown>[]) ?? [];

  const center = (
    <PanelScrollArea className="p-8 animate-fade-in">
      <PageHeader
        title="Impact Analysis"
        subtitle="Blast radius, dataset lineage, dead code, and clone detection"
        actions={
          tab === "impact" ? (
            <Button
              variant="secondary"
              size="sm"
              onClick={() => impactMutation.mutate()}
              disabled={
                impactMutation.isPending ||
                (!fieldMode && !name.trim()) ||
                (fieldMode && !(copybook.trim() || name.trim()))
              }
            >
              {impactMutation.isPending ? <Loader2 className="animate-spin" size={14} /> : "Analyze"}
            </Button>
          ) : tab === "lineage" ? (
            <Button
              variant="secondary"
              size="sm"
              onClick={() => lineageMutation.mutate()}
              disabled={lineageMutation.isPending || !dsn.trim()}
            >
              {lineageMutation.isPending ? <Loader2 className="animate-spin" size={14} /> : "Trace lineage"}
            </Button>
          ) : tab === "dead" ? (
            <Button
              variant="secondary"
              size="sm"
              onClick={() => deadMutation.mutate()}
              disabled={deadMutation.isPending}
            >
              {deadMutation.isPending ? <Loader2 className="animate-spin" size={14} /> : "Scan dead code"}
            </Button>
          ) : (
            <Button
              variant="secondary"
              size="sm"
              onClick={() => clonesMutation.mutate()}
              disabled={clonesMutation.isPending}
            >
              {clonesMutation.isPending ? <Loader2 className="animate-spin" size={14} /> : "Find clones"}
            </Button>
          )
        }
      />

      <div className="flex flex-wrap gap-1 mb-6 border-b border-overlay pb-2">
        {TABS.map((t) => (
          <button
            key={t.id}
            type="button"
            onClick={() => setTab(t.id)}
            className={cn(
              "rounded-md px-3 py-1.5 text-xs font-medium transition-colors",
              tab === t.id ? "bg-overlay-muted text-cx-text" : "text-cx-muted hover:bg-overlay-hover",
            )}
          >
            {t.label}
          </button>
        ))}
      </div>

      {tab === "impact" && (
        <>
          <Card padding="md" className="mb-6 space-y-4">
            <div className="flex flex-wrap gap-4 items-end">
              <label className="flex flex-col gap-1 text-xs text-cx-muted">
                Mode
                <select
                  className="rounded-md border border-overlay bg-surface-panel px-3 py-2 text-sm text-cx-text"
                  value={fieldMode ? "field" : "entity"}
                  onChange={(e) => setFieldMode(e.target.value === "field")}
                >
                  <option value="entity">Entity impact</option>
                  <option value="field">Field impact</option>
                </select>
              </label>

              {!fieldMode ? (
                <>
                  <label className="flex flex-col gap-1 text-xs text-cx-muted">
                    Entity type
                    <select
                      className="rounded-md border border-overlay bg-surface-panel px-3 py-2 text-sm text-cx-text"
                      value={entityType}
                      onChange={(e) => setEntityType(e.target.value)}
                    >
                      {ENTITY_TYPES.map((t) => (
                        <option key={t.value} value={t.value}>{t.label}</option>
                      ))}
                    </select>
                  </label>
                  <label className="flex flex-col gap-1 text-xs text-cx-muted grow min-w-[12rem]">
                    Name
                    <input
                      className="rounded-md border border-overlay bg-surface-panel px-3 py-2 font-mono text-sm text-cx-text"
                      value={name}
                      onChange={(e) => setName(e.target.value)}
                      placeholder="PROGRAM / COPYBOOK / DSN"
                      onKeyDown={(e) => e.key === "Enter" && impactMutation.mutate()}
                    />
                  </label>
                </>
              ) : (
                <>
                  <label className="flex flex-col gap-1 text-xs text-cx-muted grow min-w-[10rem]">
                    Copybook
                    <input
                      className="rounded-md border border-overlay bg-surface-panel px-3 py-2 font-mono text-sm text-cx-text"
                      value={copybook}
                      onChange={(e) => setCopybook(e.target.value)}
                      placeholder="CUSTREC"
                    />
                  </label>
                  <label className="flex flex-col gap-1 text-xs text-cx-muted grow min-w-[10rem]">
                    Field
                    <input
                      className="rounded-md border border-overlay bg-surface-panel px-3 py-2 font-mono text-sm text-cx-text"
                      value={field}
                      onChange={(e) => setField(e.target.value)}
                      placeholder="CUST-ID"
                    />
                  </label>
                </>
              )}

              <label className="flex flex-col gap-1 text-xs text-cx-muted w-24">
                Radius
                <input
                  type="number"
                  min={1}
                  max={8}
                  className="rounded-md border border-overlay bg-surface-panel px-3 py-2 text-sm text-cx-text"
                  value={radius}
                  onChange={(e) => setRadius(Number(e.target.value) || 3)}
                />
              </label>
            </div>
          </Card>

          {impactMutation.isError && (
            <p className="text-sm text-cx-danger mb-4">{String(impactMutation.error)}</p>
          )}

          {data && (
            <div className="space-y-3">
              <p role="status" className="px-4 py-2 text-xs text-cx-muted">
            {indexStatus}.
            {estateStatus?.indexed_at
              ? ` Last indexed ${new Date(estateStatus.indexed_at).toLocaleString()}.`
              : " Last index time unavailable."}
            {estateStatus?.unresolved_dependencies != null &&
              ` ${estateStatus.unresolved_dependencies.toLocaleString()} dependencies lack an indexed target.`}
          </p>
              <CoverageBanner data={data} />
              <p className="text-sm text-cx-muted mb-2">
                {Object.entries(summary)
                  .map(([k, v]) => `${k}: ${v}`)
                  .join(" · ") || `${affected.length} affected`}
              </p>
              {affected.map((a, i) => (
                <Card
                  key={i}
                  padding="md"
                  hover
                  className="cursor-pointer"
                  onClick={() => {
                    const kind = String(a.type ?? entityType);
                    const n = String(a.name ?? "");
                    if (!n) return;
                    setGraphCenter({ kind, name: n.toUpperCase() });
                    setActiveWorkspace("dependency");
                  }}
                >
                  <div className="flex items-start justify-between gap-4">
                    <div>
                      <p className="font-mono font-semibold text-cx-text">
                        {a.type}: {a.name}
                      </p>
                      {a.reason && <p className="text-xs text-cx-muted mt-1">{a.reason}</p>}
                    </div>
                    <div className="text-right shrink-0">
                      <div className="text-lg font-semibold text-cx-text">
                        {a.impact_score?.toFixed(2) ?? "—"}
                      </div>
                      <div className="text-[10px] uppercase text-cx-muted">
                        {a.confidence_label ?? `hop ${a.depth ?? "?"}`}
                      </div>
                    </div>
                  </div>
                </Card>
              ))}
              {!affected.length && (
                <p className="text-cx-muted text-sm">No downstream impact found for this target.</p>
              )}
              {testRecs.length > 0 && (
                <div className="mt-6">
                  <SectionLabel>Regression test scope</SectionLabel>
                  <p className="mb-2 text-xs text-cx-muted">
                    Programs, jobs, and copybooks recommended for re-test after this change.
                  </p>
                  <ul className="space-y-2">
                    {testRecs.map((t, i) => (
                      <li
                        key={`${t.kind}-${t.name}-${i}`}
                        className="rounded-md border border-overlay bg-overlay-subtle px-3 py-2 text-xs"
                      >
                        <span className="font-mono font-medium text-cx-text">
                          {t.kind}: {t.name}
                        </span>
                        {t.reason && <p className="mt-0.5 text-cx-muted">{t.reason}</p>}
                      </li>
                    ))}
                  </ul>
                </div>
              )}
            </div>
          )}
        </>
      )}

      {tab === "lineage" && (
        <>
          <Card padding="md" className="mb-6 space-y-4">
            <label className="flex flex-col gap-1 text-xs text-cx-muted">
              Dataset DSN
              <input
                className="rounded-md border border-overlay bg-surface-panel px-3 py-2 font-mono text-sm text-cx-text"
                value={dsn}
                onChange={(e) => setDsn(e.target.value)}
                placeholder="HLQ.DATASET.NAME"
                onKeyDown={(e) => e.key === "Enter" && dsn.trim() && lineageMutation.mutate()}
              />
            </label>
          </Card>
          {lineageMutation.isError && (
            <p className="text-sm text-cx-danger mb-4">{String(lineageMutation.error)}</p>
          )}
          {lineageData && (
            <div className="space-y-4">
              <p className="text-sm text-cx-muted font-mono">
                DSN: {String(lineageData.dsn ?? dsn)} · jobs:{" "}
                {((lineageData.jobs as unknown[]) ?? []).length}
              </p>
              {(
                [
                  ["Producers", lineageData.producers],
                  ["Consumers", lineageData.consumers],
                ] as const
              ).map(([label, rows]) => (
                <div key={label}>
                  <SectionLabel>{label}</SectionLabel>
                  <div className="space-y-2 mt-2">
                    {((rows as Record<string, unknown>[]) ?? []).length === 0 && (
                      <p className="text-xs text-cx-muted">None found.</p>
                    )}
                    {((rows as Record<string, unknown>[]) ?? []).map((row, i) => (
                      <Card
                        key={`${label}-${i}`}
                        padding="md"
                        hover
                        className="cursor-pointer"
                        onClick={() => {
                          const n = String(row.name ?? "");
                          if (!n) return;
                          setGraphCenter({ kind: String(row.kind ?? "jcl_job"), name: n.toUpperCase() });
                          setActiveWorkspace("dependency");
                        }}
                      >
                        <p className="font-mono text-sm text-cx-text">
                          {String(row.kind ?? "job")}: {String(row.name ?? "")}
                        </p>
                      </Card>
                    ))}
                  </div>
                </div>
              ))}
            </div>
          )}
        </>
      )}

      {tab === "dead" && (
        <>
          {deadMutation.isError && (
            <p className="text-sm text-cx-danger mb-4">{String(deadMutation.error)}</p>
          )}
          {!deadData && !deadMutation.isPending && (
            <p className="text-sm text-cx-muted mb-4">
              Scan the estate for programs never called and copybooks never included.
            </p>
          )}
          {deadData && (
            <div className="space-y-4">
              <p className="text-sm text-cx-muted">
                Unused programs: {unusedPrograms.length} · Unused copybooks: {unusedCopybooks.length}
              </p>
              {[
                ["Unused programs", unusedPrograms],
                ["Unused copybooks", unusedCopybooks],
              ].map(([label, rows]) => (
                <div key={String(label)}>
                  <SectionLabel>{String(label)}</SectionLabel>
                  <div className="space-y-2 mt-2">
                    {(rows as Record<string, unknown>[]).length === 0 && (
                      <p className="text-xs text-cx-muted">None found.</p>
                    )}
                    {(rows as Record<string, unknown>[]).map((row, i) => (
                      <Card
                        key={`${label}-${i}`}
                        padding="md"
                        hover
                        className="cursor-pointer"
                        onClick={() => {
                          const n = String(row.name ?? "");
                          if (!n) return;
                          setGraphCenter({
                            kind: String(row.type ?? "program"),
                            name: n.toUpperCase(),
                          });
                          setActiveWorkspace("dependency");
                        }}
                      >
                        <p className="font-mono text-sm text-cx-text">
                          {String(row.type ?? "")}: {String(row.name ?? "")}
                        </p>
                        {row.reason != null && (
                          <p className="text-xs text-cx-muted mt-1">{String(row.reason)}</p>
                        )}
                      </Card>
                    ))}
                  </div>
                </div>
              ))}
            </div>
          )}
        </>
      )}

      {tab === "clones" && (
        <>
          {clonesMutation.isError && (
            <p className="text-sm text-cx-danger mb-4">{String(clonesMutation.error)}</p>
          )}
          {!clonesData && !clonesMutation.isPending && (
            <p className="text-sm text-cx-muted mb-4">
              Detect near-duplicate paragraphs via normalized fingerprints.
            </p>
          )}
          {clonesData && (
            <div className="space-y-3">
              <p className="text-sm text-cx-muted">
                {Number(clonesData.count ?? cloneGroups.length)} clone group(s)
                {clonesData.note != null ? ` — ${String(clonesData.note)}` : ""}
              </p>
              {cloneGroups.map((g, i) => (
                <Card key={i} padding="md">
                  <div className="flex items-start justify-between gap-4">
                    <div>
                      <p className="font-mono text-sm text-cx-text">
                        fingerprint {String(g.fingerprint ?? "—")}
                      </p>
                      <p className="text-xs text-cx-muted mt-1">
                        programs: {((g.programs as string[]) ?? []).join(", ") || "—"}
                      </p>
                    </div>
                    <div className="text-lg font-semibold text-cx-text shrink-0">
                      {Number(g.count ?? 0)}
                    </div>
                  </div>
                </Card>
              ))}
              {!cloneGroups.length && (
                <p className="text-cx-muted text-sm">No clone groups found.</p>
              )}
            </div>
          )}
        </>
      )}
    </PanelScrollArea>
  );

  const right = (
    <div className="p-4 space-y-3">
      <SectionLabel>Impact AI</SectionLabel>
      <AICard title="Blast radius" confidence={86}>
        Run entity or field impact, then open lineage, dead code, or clones from the tabs above.
      </AICard>
      <Button
        variant="secondary"
        size="sm"
        className="w-full justify-start gap-2"
        onClick={() => {
          const n = fieldMode ? copybook.trim() : name.trim();
          if (!n) return;
          setGraphCenter({
            kind: fieldMode ? "copybook" : entityType,
            name: n.toUpperCase(),
          });
          setActiveWorkspace("dependency");
        }}
      >
        <GitBranch size={14} /> Open dependency graph
      </Button>
      <Button
        variant="secondary"
        size="sm"
        className="w-full justify-start gap-2"
        onClick={() => {
          const subject = name.trim() || copybook.trim();
          if (subject) {
            useWorkspaceStore.getState().setInvestigationPrefill(
              `What could a change to ${subject} affect? Cite the evidence, identify coverage gaps, and recommend tests.`,
            );
          }
          setActiveWorkspace("investigation");
        }}
      >
        Continue in Investigation
      </Button>
    </div>
  );

  return (
    <ShellPanels
      left={
        <div className="p-4 text-xs">
          <Radar size={16} className="text-cx-muted mb-2" />
          <p className="text-cx-muted mb-3">Impact, lineage, dead code, and clones over the estate graph.</p>
          <div className="space-y-1">
            {TABS.map((t) => (
              <button
                key={t.id}
                type="button"
                onClick={() => setTab(t.id)}
                className={cn(
                  "block w-full rounded-lg px-2 py-1.5 text-left text-xs transition-colors",
                  tab === t.id ? "bg-overlay-muted text-cx-text" : "text-cx-muted hover:bg-overlay-hover",
                )}
              >
                {t.label}
              </button>
            ))}
          </div>
        </div>
      }
      center={center}
      right={right}
      background="investigation"
      rightOpen
    />
  );
}
