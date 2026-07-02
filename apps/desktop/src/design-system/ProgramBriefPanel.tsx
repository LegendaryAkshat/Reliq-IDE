import { useMemo, useState } from "react";

import { useQuery } from "@tanstack/react-query";
import { Clock, ChevronDown, ChevronRight, Loader2, Network, Shield } from "lucide-react";

import { api, type SubgraphResponse } from "@/api/client";
import { AICard } from "@/design-system/AICard";
import { Button } from "@/design-system/Button";
import { Card } from "@/design-system/Card";
import { MetricCard } from "@/design-system/MetricCard";
import { PageHeader } from "@/design-system/PageHeader";
import { GroupedReferenceList } from "@/design-system/GroupedReferenceList";
import { PanelScrollArea } from "@/design-system/PanelScrollArea";
import { mapImpactDependencies, mapImpactDependents } from "@/design-system/ReferenceList";
import { StatusBadge } from "@/design-system/StatusBadge";
import { groupKindLabel } from "@/design-system/graph/constants/guideViewKinds";

function riskStatus(risk: string | undefined): string {
  if (risk === "high") return "critical";
  if (risk === "medium") return "warning";
  return "healthy";
}

export interface ProgramBriefPanelProps {
  projectId: string;
  kind: string;
  name: string;
  subgraphGroups?: SubgraphResponse["groups"];
  onSelectEntity: (item: { kind: string; name: string; id?: string }) => void;
  onOpenMap: () => void;
  onOpenSource?: () => void;
  onShowReferences?: () => void;
  className?: string;
}

export function ProgramBriefPanel({
  projectId,
  kind,
  name,
  subgraphGroups,
  onSelectEntity,
  onOpenMap,
  onOpenSource,
  onShowReferences,
  className,
}: ProgramBriefPanelProps) {
  const [estateExpanded, setEstateExpanded] = useState(true);

  const { data: health } = useQuery({
    queryKey: ["health"],
    queryFn: () => api.health(),
  });

  const { data: intel, isLoading, isError } = useQuery({
    queryKey: ["program-intel", projectId, kind, name],
    queryFn: () => api.programIntelligence(projectId, kind, name),
    enabled: !!projectId && !!name,
  });

  const dependencyRisk = String(intel?.dependency_risk ?? intel?.risk ?? "low");
  const aiConfidence = typeof intel?.ai_confidence === "number" ? intel.ai_confidence : undefined;

  const impact = intel?.impact as {
    dependencies?: { to_id?: string; to_name: string; to_kind?: string; rel_type?: string }[];
    dependents?: { from_id?: string; from_name: string; from_kind?: string; rel_type?: string }[];
  } | undefined;

  const dependencies = useMemo(() => mapImpactDependencies(impact?.dependencies), [impact?.dependencies]);
  const dependents = useMemo(() => mapImpactDependents(impact?.dependents), [impact?.dependents]);

  const groups = subgraphGroups ?? [];

  if (isLoading) {
    return (
      <div className="flex h-full items-center justify-center text-cx-muted">
        <Loader2 className="animate-spin" size={28} />
      </div>
    );
  }

  if (isError || !intel) {
    return (
      <div className="flex h-full items-center justify-center px-8 text-center text-sm text-cx-muted">
        Could not load program summary for {name}.
      </div>
    );
  }

  const fanIn = Number(intel.fan_in ?? 0);
  const fanOut = Number(intel.fan_out ?? 0);

  return (
    <PanelScrollArea
      outerClassName={className}
      className="program-explorer-hero gap-5 p-6 animate-fade-in"
    >
      <PageHeader
        gradient
        title={name}
        subtitle={String(intel.business_purpose ?? "")}
        actions={
          <StatusBadge status={riskStatus(dependencyRisk)} label={`${dependencyRisk} dependency risk`} />
        }
      />

      <Card padding="lg" className="stagger-1 animate-slide-up">
        <div className="grid grid-cols-2 gap-3 md:grid-cols-4">
          <MetricCard label="Fan-in" value={String(intel.fan_in ?? 0)} trend="neutral" trendLabel="programs that use this" />
          <MetricCard label="Fan-out" value={String(intel.fan_out ?? 0)} trend="neutral" trendLabel="things this uses" />
          <MetricCard
            label="Dependency risk"
            value={dependencyRisk}
            icon={<Shield size={14} />}
            trend={dependencyRisk === "high" ? "up" : "neutral"}
            trendLabel={`${intel.dependency_count ?? 0} total connections`}
          />
          <MetricCard
            label="Last modified"
            value={String(intel.modified ?? "—").slice(0, 10)}
            icon={<Clock size={14} />}
          />
        </div>
      </Card>

      <AICard
        title="Summary"
        subtitle={health?.ai_configured ? "AI-assisted estate summary" : "Estate analysis from dependency graph"}
        confidence={aiConfidence}
        tools={health?.ai_configured ? ["semantic"] : ["graph"]}
        className="stagger-2 animate-slide-up"
      >
        <p className="text-sm leading-relaxed">{String(intel.ai_summary ?? "")}</p>
      </AICard>

      <Card padding="md" className="stagger-3 animate-slide-up">
        <div className="mb-4 flex flex-wrap items-center justify-between gap-2">
          <p className="text-xs text-cx-muted">
            {fanOut} outbound · {fanIn} inbound
          </p>
          {onShowReferences && (dependencies.length > 0 || dependents.length > 0) && (
            <Button variant="ghost" size="sm" onClick={onShowReferences}>
              Open references panel
            </Button>
          )}
        </div>
        <GroupedReferenceList
          dependencies={dependencies}
          dependents={dependents}
          dependenciesLabel="What it uses"
          dependentsLabel="What uses it"
          onSelect={(item, _direction) =>
            onSelectEntity({ kind: item.kind ?? "program", name: item.name, id: item.id })
          }
          emptyMessage="No direct connections found in the estate."
        />
      </Card>

      {groups.length > 0 && (
        <Card padding="sm" className="stagger-4 animate-slide-up">
          <button
            type="button"
            onClick={() => setEstateExpanded((v) => !v)}
            className="flex w-full items-center justify-between px-3 py-2 text-left"
          >
            <span className="text-[11px] font-semibold uppercase tracking-wider text-cx-muted">
              Also in the estate
            </span>
            {estateExpanded ? <ChevronDown size={14} className="text-cx-muted" /> : <ChevronRight size={14} className="text-cx-muted" />}
          </button>
          {estateExpanded && (
            <ul className="space-y-1 border-t border-overlay px-3 py-2">
              {groups.map((g) => {
                const hidden = g.hidden_count ?? 0;
                return (
                  <li
                    key={g.kind}
                    className="flex items-center justify-between rounded-md px-2 py-1.5 text-xs hover:bg-overlay-subtle"
                  >
                    <span className="text-cx-text">{groupKindLabel(g.kind)}</span>
                    <span className="text-cx-muted">
                      {g.count}
                      {hidden > 0 && (
                        <span className="ml-1 text-[10px]">({hidden} hidden in Guide view)</span>
                      )}
                    </span>
                  </li>
                );
              })}
            </ul>
          )}
        </Card>
      )}

      <div className="flex flex-wrap items-center gap-3 pb-4 stagger-5 animate-slide-up">
        <Button variant="primary" size="md" onClick={onOpenMap} className="gap-2">
          <Network size={16} />
          See dependency map
        </Button>
        {onOpenSource && (
          <Button variant="secondary" size="md" onClick={onOpenSource}>
            Open source
          </Button>
        )}
      </div>
    </PanelScrollArea>
  );
}
