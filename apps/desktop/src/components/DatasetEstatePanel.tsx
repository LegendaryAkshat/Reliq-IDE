import { FileCode, Loader2, Network } from "lucide-react";

import type { api } from "@/api/client";
import { Button } from "@/design-system/Button";
import { Card } from "@/design-system/Card";
import { MetricCard } from "@/design-system/MetricCard";
import { PanelScrollArea } from "@/design-system/PanelScrollArea";
import { StatusBadge } from "@/design-system/StatusBadge";
import { groupKindLabel } from "@/design-system/graph/constants/guideViewKinds";

type DatasetDetail = Awaited<ReturnType<typeof api.datasetDetail>>;

function formatPropValue(value: unknown): string {
  if (value === null || value === undefined) return "—";
  if (typeof value === "boolean") return value ? "Yes" : "No";
  if (typeof value === "object") return JSON.stringify(value);
  return String(value);
}

const PROP_LABELS: Record<string, string> = {
  dsn: "DSN",
  library: "Library / HLQ",
  ddname: "DD name",
  disposition: "Disposition",
  is_temp: "Temporary",
  disp: "Disposition",
};

export function DatasetEstatePanel({
  name,
  detail,
  isLoading,
  onOpenJcl,
  onOpenGraph,
}: {
  name: string;
  detail?: DatasetDetail;
  isLoading: boolean;
  onOpenJcl: (path: string) => void;
  onOpenGraph: () => void;
}) {
  if (isLoading) {
    return (
      <div className="flex h-full items-center justify-center">
        <Loader2 className="animate-spin text-cx-muted" />
      </div>
    );
  }

  const properties = detail?.properties ?? {};
  const propEntries = Object.entries(properties).filter(
    ([key, value]) => key !== "name" && value !== null && value !== undefined && value !== "",
  );

  return (
    <PanelScrollArea className="gap-5 p-8 animate-fade-in">
      <div>
        <h2 className="font-mono text-xl font-semibold tracking-tight">{name}</h2>
        <p className="mt-1 text-sm text-cx-muted">Mainframe dataset · indexed from JCL / estate analysis</p>
        <div className="mt-3 flex flex-wrap gap-2">
          <StatusBadge status="healthy" label="Estate entity" animated={false} />
          <StatusBadge
            status={(detail?.usage_count ?? 0) > 5 ? "warning" : "healthy"}
            label={`${detail?.usage_count ?? 0} JCL reference${(detail?.usage_count ?? 0) === 1 ? "" : "s"}`}
            animated={false}
          />
        </div>
      </div>

      <Card padding="lg">
        <div className="grid grid-cols-2 gap-3 md:grid-cols-3">
          <MetricCard label="DSN" value={name} />
          <MetricCard label="Library" value={formatPropValue(properties.library ?? name.split(".")[0])} />
          <MetricCard label="JCL references" value={String(detail?.usage_count ?? 0)} />
        </div>
      </Card>

      {propEntries.length > 0 && (
        <Card padding="md">
          <h3 className="mb-3 text-[11px] font-semibold uppercase tracking-wider text-cx-muted">Properties</h3>
          <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-2 text-xs">
            {propEntries.map(([key, value]) => (
              <div key={key} className="contents">
                <dt className="text-cx-muted">{PROP_LABELS[key] ?? key.replace(/_/g, " ")}</dt>
                <dd className="font-mono text-cx-text">{formatPropValue(value)}</dd>
              </div>
            ))}
          </dl>
        </Card>
      )}

      {(detail?.jcl_files?.length ?? 0) > 0 && (
        <Card padding="md">
          <h3 className="mb-3 text-[11px] font-semibold uppercase tracking-wider text-cx-muted">Found in JCL</h3>
          <ul className="space-y-1">
            {detail!.jcl_files.map((path) => {
              const fileName = path.split(/[/\\]/).pop() ?? path;
              return (
                <li key={path}>
                  <button
                    type="button"
                    onClick={() => onOpenJcl(path)}
                    className="flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left text-xs font-mono transition-colors hover:bg-overlay-hover"
                  >
                    <FileCode size={13} className="shrink-0 text-cx-muted" />
                    <span className="min-w-0 flex-1 truncate">{fileName}</span>
                    <span className="truncate text-[10px] text-cx-muted">{path}</span>
                  </button>
                </li>
              );
            })}
          </ul>
        </Card>
      )}

      <Card padding="md">
        <h3 className="mb-3 text-[11px] font-semibold uppercase tracking-wider text-cx-muted">Used by</h3>
        {(detail?.dependents?.length ?? 0) > 0 ? (
          <ul className="space-y-1">
            {detail!.dependents.map((ref, i) => (
              <li
                key={`${ref.id}-${i}`}
                className="flex flex-wrap items-center gap-2 rounded-md px-2 py-1.5 text-xs hover:bg-overlay-subtle"
              >
                <span className="rounded border border-overlay-strong bg-overlay-hover px-1.5 py-0.5 text-[9px] font-semibold uppercase text-cx-muted">
                  {ref.rel_type.replace(/_/g, " ")}
                </span>
                <span className="font-mono text-cx-text">{ref.name}</span>
                <span className="text-cx-muted">({groupKindLabel(ref.kind)})</span>
                {ref.source_file && (
                  <button
                    type="button"
                    onClick={() => onOpenJcl(ref.source_file!)}
                    className="ml-auto truncate text-[10px] text-interactive hover:underline"
                  >
                    {ref.source_file.split(/[/\\]/).pop()}
                    {ref.line ? `:${ref.line}` : ""}
                  </button>
                )}
              </li>
            ))}
          </ul>
        ) : (
          <p className="text-xs text-cx-muted">No inbound JCL or program references found for this dataset in the estate.</p>
        )}
      </Card>

      <div className="flex flex-wrap gap-2 pb-4">
        <Button variant="primary" size="sm" className="gap-2" onClick={onOpenGraph}>
          <Network size={14} />
          Open in dependency graph
        </Button>
      </div>

      <p className="text-[11px] leading-relaxed text-cx-muted">
        Mainframe datasets are not files in this project folder. Content preview requires a host connection or a mapped
        sample file. This view shows how the dataset is referenced across JCL and the estate graph.
      </p>
    </PanelScrollArea>
  );
}
