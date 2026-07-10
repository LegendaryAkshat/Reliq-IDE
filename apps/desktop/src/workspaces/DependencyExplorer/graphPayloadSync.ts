import type { SubgraphResponse } from "@/api/client";
import type { GraphPayload } from "@/design-system/graph";
import { subgraphToPayload } from "@/design-system/graph/utils/graphTransform";

/**
 * Stable key for subgraph payload sync.
 * Effect deps must use query inputs (data, centerKind, …) — never graphPayload state
 * that the same effect sets with a new object reference.
 */
export function graphPayloadSyncKey(
  centerKind: string,
  centerName: string,
  apiDepth: number,
  viewMode: string,
  data: SubgraphResponse | undefined,
): string | null {
  if (!data?.center) return null;
  return `${centerKind}|${centerName}|${apiDepth}|${viewMode}|${data.center.id}|${data.nodes.length}|${data.edges.length}`;
}

export type GraphPayloadSyncResult =
  | { action: "clear" }
  | { action: "noop" }
  | { action: "set"; payload: GraphPayload; key: string };

export function resolveGraphPayloadSync(
  centerKind: string,
  centerName: string,
  apiDepth: number,
  viewMode: string,
  data: SubgraphResponse | undefined,
  lastKey: string | null,
): GraphPayloadSyncResult {
  const key = graphPayloadSyncKey(centerKind, centerName, apiDepth, viewMode, data);
  if (!key) {
    return { action: "clear" };
  }
  if (key === lastKey) {
    return { action: "noop" };
  }
  return { action: "set", payload: subgraphToPayload(data!), key };
}
