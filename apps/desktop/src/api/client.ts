import { invoke } from "@tauri-apps/api/core";
import { isTauri } from "@/lib/tauri";
import {
  cacheDisplaySnapshot,
  displayCacheKey,
  readDisplaySnapshot,
} from "@/api/displayCache";
import {
  loadConnectionSettings,
  resolveAuthToken,
  resolveRemoteApiUrl,
} from "@/api/transport";

export class ApiError extends Error {
  constructor(
    message: string,
    public status: number,
  ) {
    super(message);
  }
}

const CACHEABLE_PREFIXES = [
  "/v1/projects/",
];

function isCacheablePath(path: string): boolean {
  return CACHEABLE_PREFIXES.some((p) => path.includes(p))
    && (path.includes("/estate/graph")
      || path.includes("/dependency/subgraph")
      || path.includes("/dashboard")
      || path.includes("/entity")
      || path.includes("/file"));
}

function projectIdFromPath(path: string): string | null {
  const m = path.match(/\/v1\/projects\/([^/?]+)/);
  return m?.[1] ?? null;
}

async function requestRemote<T>(
  baseUrl: string,
  path: string,
  init?: RequestInit,
  token?: string | null,
): Promise<T> {
  const headers: Record<string, string> = {
    "Content-Type": "application/json",
    ...(init?.headers as Record<string, string> | undefined),
  };
  if (token) {
    headers.Authorization = `Bearer ${token}`;
  }

  const res = await fetch(`${baseUrl}${path}`, {
    ...init,
    headers,
  });

  const body = await res.json().catch(() => ({}));
  if (!res.ok) {
    const message =
      typeof body?.error === "string"
        ? body.error
        : typeof body === "string"
          ? body
          : `Request failed (${res.status})`;
    throw new ApiError(message, res.status);
  }
  return body as T;
}

async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const settings = loadConnectionSettings();
  const remoteUrl = resolveRemoteApiUrl(settings);
  const token = resolveAuthToken(settings);

  if (remoteUrl) {
    try {
      const data = await requestRemote<T>(remoteUrl, path, init, token);
      const projectId = projectIdFromPath(path);
      if (projectId && isCacheablePath(path)) {
        void cacheDisplaySnapshot(projectId, displayCacheKey(path), data);
      }
      return data;
    } catch (error) {
      const projectId = projectIdFromPath(path);
      if (projectId && isCacheablePath(path) && error instanceof ApiError && error.status >= 500) {
        const cached = await readDisplaySnapshot<T>(projectId, displayCacheKey(path));
        if (cached) return cached;
      }
      throw error;
    }
  }

  if (!isTauri()) {
    throw new ApiError(
      "Backend requires the Reliq desktop app or a configured RELIQ Server URL.",
      503,
    );
  }

  try {
    const method = init?.method || "GET";
    const body = init?.body ? JSON.parse(init.body as string) : null;

    let urlPath = path;
    let query: Record<string, string> | null = null;
    const qIdx = path.indexOf("?");
    if (qIdx !== -1) {
      urlPath = path.substring(0, qIdx);
      const params = new URLSearchParams(path.substring(qIdx + 1));
      query = {};
      params.forEach((value, key) => {
        query![key] = value;
      });
    }

    const res = await invoke<T>("call_codebase_api", {
      method,
      path: urlPath,
      query,
      body,
    });

    const projectId = projectIdFromPath(path);
    if (projectId && isCacheablePath(path)) {
      void cacheDisplaySnapshot(projectId, displayCacheKey(path), res);
    }
    return res;
  } catch (error) {
    const projectId = projectIdFromPath(path);
    if (projectId && isCacheablePath(path)) {
      const cached = await readDisplaySnapshot<T>(projectId, displayCacheKey(path));
      if (cached) return cached;
    }
    throw new ApiError(
      typeof error === "string"
        ? error
        : error instanceof Error
          ? error.message
          : "Failed to contact backend service.",
      500,
    );
  }
}

async function requestWithTimeout<T>(path: string, init?: RequestInit, timeoutMs = 60_000): Promise<T> {
  let timer: ReturnType<typeof setTimeout> | undefined;
  try {
    return await Promise.race([
      request<T>(path, init),
      new Promise<T>((_, reject) => {
        timer = setTimeout(
          () => reject(new ApiError("Search timed out after 60 seconds. The estate may still be indexing.", 408)),
          timeoutMs,
        );
      }),
    ]);
  } finally {
    if (timer !== undefined) clearTimeout(timer);
  }
}

export interface RegisterResponse {
  project_id: string;
  name: string;
  root_path: string;
  status: string;
}

export interface WorkspaceResponse {
  project_id: string;
  root_path: string;
  file_count: number;
  extension_count: number;
  scan_seconds: number;
  extensions: { ext: string; label: string; count: number }[];
  cache: Record<string, number | string>;
}

export interface TreeGroup {
  ext: string;
  label: string;
  files: { name: string; path: string; size_bytes: number }[];
}

export interface FileResponse {
  path: string;
  name: string;
  extension: string;
  content: string;
  line_count: number;
  size_bytes?: number;
  preview?: "text" | "image" | "binary";
  mime_type?: string;
  content_base64?: string;
}

export interface CobolFlowNodePayload {
  id: string;
  cat: "para" | "res";
  type: string;
  shape: string;
  sub?: string;
  label: string;
  detail?: string;
  x: number;
  y: number;
  w: number;
  h: number;
  line?: number;
  blockId?: string;
}

export interface CobolFlowEdgePayload {
  from: string;
  to: string;
  kind: "flow" | "perform" | "goto" | "res" | "copy";
  thru?: boolean;
  label?: string;
  resType?: string;
  linkKind?: string;
  corridor?: number;
  condition?: string;
}

export interface CobolFlowGraph {
  nodes: CobolFlowNodePayload[];
  edges: CobolFlowEdgePayload[];
  swimlanes?: { id?: string; label: string; x: number; w: number }[];
  sections?: { name: string; x: number; w: number; y1: number; y2: number }[];
  resCols?: { x: number; w?: number; name?: string; label?: string; type?: string }[];
  copyPanel?: {
    x: number;
    y: number;
    w: number;
    h: number;
    name?: string;
    label?: string;
    gapAfter?: number;
    pad?: number;
  };
  thruGroups?: unknown[];
  paraX?: number;
  paraW?: number;
  baseW?: number;
  baseH?: number;
  routeZone?: {
    leftGutterLeft: number;
    leftGutterRight: number;
    rightGutterLeft: number;
    labelLaneRight?: number;
  };
  gutterW?: number;
  corridorGap?: number;
  corridorCols?: number;
  leftCorridorCols?: number;
  rightCorridorCols?: number;
  divInfo?: Record<string, unknown>;
  programMeta?: Record<string, unknown>;
  ui?: {
    bg?: string;
    nodeText?: string;
    nodeSub?: string;
    flowColor?: string;
    perfColor?: string;
    gotoColor?: string;
    resColor?: string;
    selColor?: string;
    colors?: Record<string, [string, string]>;
    resColors?: Record<string, string>;
  };
}

export interface JclFlowNodePayload {
  id: string;
  type: string;
  label: string;
  x: number;
  y: number;
  w: number;
  h: number;
  line?: number;
  file?: string;
  subtitle?: string;
  tooltip?: string;
  cond?: string;
  section?: number;
  externalKey?: string;
  procGroupId?: string;
  hasChildren?: boolean;
  childIds?: string[];
  boxX?: number;
  boxY?: number;
  boxW?: number;
  boxH?: number;
  spineY?: number;
  collapsedY?: number;
  bandTop?: number;
  bandH?: number;
  meta?: Record<string, unknown>;
}

export interface JclFlowEdgePayload {
  from: string;
  to: string;
  label: string;
  kind: string;
  role?: string;
  dashed?: boolean;
}

export interface JclFlowGraph {
  nodes: JclFlowNodePayload[];
  edges: JclFlowEdgePayload[];
  swimlanes?: { id?: string; label: string; x: number; w: number }[];
  sections?: { label: string; x: number; w: number }[];
  baseW?: number;
  baseH?: number;
  sectionGap?: number;
  colors?: Record<string, [string, string]>;
  themes?: Record<string, Record<string, string>>;
  ui?: Record<string, string>;
  extMap?: Record<string, string>;
  related?: Record<string, string>;
  summaryHtml?: string;
}

export interface ViewerUsedByEntry {
  name: string;
  kind: string;
  path?: string | null;
  rel_type: string;
  line?: number | null;
}

export interface ViewerResponse {
  path: string;
  kind: "cobol" | "jcl" | "generic";
  html: string;
  graph?: CobolFlowGraph | JclFlowGraph | null;
  summary_html?: string | null;
  used_by?: ViewerUsedByEntry[];
}

export interface AnswerEvidence {
  citation: string;
  snippet: string;
}

export interface AnswerBlock {
  program: string;
  score: number;
  purpose?: string;
  evidences: AnswerEvidence[];
}

export interface BusinessSearchResponse {
  results?: Record<string, unknown>[];
  warnings?: string[];
  answer_blocks?: AnswerBlock[];
  rag_mode?: string;
  answer?: string;
}

export interface ChatResponse {
  answer: string;
  sources: { kind: string; label: string; detail: string; score?: number }[];
  context_preview?: string;
  rag_mode?: string;
  answer_blocks?: AnswerBlock[];
  unverifiable_claims?: { claim: string; reason: string }[];
  verified_citations?: string[];
  evidence_count?: number;
}

export interface InvestigationRecord {
  id: string;
  title: string;
  query: string;
  narrative: string;
  messages: unknown;
  sources: unknown;
  answer_blocks: unknown;
  unverifiable_claims: unknown;
  evidence_count: number;
  agent_artifacts: unknown;
  created_at: string;
  updated_at: string;
  fingerprint?: string | null;
}

export interface SubgraphNode {
  id: string;
  kind: string;
  name: string;
  health: string;
  dependency_count: number;
  group: string;
  is_center?: boolean;
  modified?: string | null;
  depth_from_center?: number;
  expandable?: boolean;
  child_count?: number;
  hidden_neighbor_count?: number;
}

export interface SubgraphResponse {
  center: { id: string; kind: string; name: string; health: string; dependency_count: number; modified?: string | null } | null;
  nodes: SubgraphNode[];
  edges: {
    from: string;
    to: string;
    rel_type: string;
    label: string;
    source_file?: string;
    line?: number | null;
    source_method?: string;
    confidence?: number;
    provenance?: "EXTRACTED" | "INFERRED" | "USER_ASSERTED" | string;
    user_asserted?: boolean;
  }[];
  groups: { kind: string; count: number; hidden_count?: number; status: string; items: SubgraphNode[] }[];
  meta?: { total_nodes: number; visible_nodes: number; filtered: boolean };
  error?: string;
}

export type AiProviderId = "openai" | "anthropic" | "openrouter" | "azure_openai" | "custom";

export interface AiSettingsPublic {
  provider: AiProviderId;
  provider_label: string;
  api_key_masked: string;
  api_key_set: boolean;
  chat_model: string;
  embedding_model: string | null;
  base_url: string | null;
  azure_deployment: string | null;
  configured: boolean;
  embeddings_available: boolean;
}

export interface AiSettingsUpdate {
  provider?: AiProviderId;
  api_key?: string;
  chat_model?: string;
  embedding_model?: string;
  base_url?: string;
  azure_deployment?: string;
  clear_key?: boolean;
}

export const api = {
  health: () =>
    request<{
      status: string;
      ai_configured?: boolean;
      ai_provider?: string;
      embeddings_available?: boolean;
      openai_key_set?: boolean;
      rag_modes?: {
        graph?: boolean;
        vector_lexical?: boolean;
        vector_semantic?: boolean;
        llm_chat?: boolean;
      };
      memory_ready?: boolean;
      memory_migration_version?: number;
      oidc_configured?: boolean;
      oidc_issuer?: string | null;
      jes_runtime?: "live" | "mock" | string;
    }>("/health"),

  getAuthSettings: () =>
    request<{
      oidc_configured: boolean;
      oidc_issuer?: string | null;
      client_id_set?: boolean;
    }>("/v1/settings/auth"),

  auditLog: (limit = 100) =>
    request<{ events: Record<string, unknown>[]; limit: number }>(
      `/v1/audit?limit=${limit}`,
    ),

  externalDocs: (q: string) =>
    request<{
      query: string;
      documents: { source: string; id: string; title: string; snippet: string; url: string }[];
      messages: string[];
      jira_configured: boolean;
      confluence_configured: boolean;
    }>(`/v1/knowledge/external-docs?q=${encodeURIComponent(q)}`),

  programDataFlow: (projectId: string, programName: string) =>
    request<{
      program?: string;
      source?: string;
      edges?: {
        source?: string;
        target?: string;
        operation?: string;
        paragraph?: string | null;
        expression?: string | null;
      }[];
      edge_count?: number;
      warnings?: string[];
    }>(`/v1/projects/${projectId}/programs/${encodeURIComponent(programName)}/data-flow`),

  entityAnnotations: (projectId: string, kind: string, name: string) =>
    request<{
      entity_id: string;
      kind: string;
      name: string;
      annotations: { id?: string; text?: string; author?: string; created_at?: string }[];
    }>(
      `/v1/projects/${projectId}/entities/${encodeURIComponent(kind)}/${encodeURIComponent(name)}/annotations`,
    ),

  postEntityAnnotation: (
    projectId: string,
    kind: string,
    name: string,
    body: { text: string; author?: string },
  ) =>
    request<{ result: Record<string, unknown> }>(
      `/v1/projects/${projectId}/entities/${encodeURIComponent(kind)}/${encodeURIComponent(name)}/annotations`,
      { method: "POST", body: JSON.stringify(body) },
    ),

  getAiSettings: () => request<AiSettingsPublic>("/v1/settings/ai"),

  saveAiSettings: (body: AiSettingsUpdate) =>
    request<AiSettingsPublic>("/v1/settings/ai", {
      method: "PUT",
      body: JSON.stringify(body),
    }),

  testAiSettings: (body: AiSettingsUpdate) =>
    request<{ ok: boolean; message?: string }>("/v1/settings/ai/test", {
      method: "POST",
      body: JSON.stringify(body),
    }),

  registerProject: (root_path: string, name = "") =>
    request<RegisterResponse>("/v1/projects/register", {
      method: "POST",
      body: JSON.stringify({ root_path, name }),
    }),

  workspace: (projectId: string) =>
    request<WorkspaceResponse>(`/v1/projects/${projectId}/workspace`),

  tree: (projectId: string, ext?: string) =>
    request<{ groups: TreeGroup[] }>(
      `/v1/projects/${projectId}/tree${ext ? `?ext=${encodeURIComponent(ext)}` : ""}`,
    ),

  file: (projectId: string, path: string) =>
    request<FileResponse>(`/v1/projects/${projectId}/file?path=${encodeURIComponent(path)}`),

  saveFile: (projectId: string, path: string, content: string) =>
    request<{ path: string; saved: boolean; line_count: number }>(`/v1/projects/${projectId}/file`, {
      method: "PUT",
      body: JSON.stringify({ path, content }),
    }),

  fileOutline: (projectId: string, path: string) =>
    request<{ path: string; extension: string; symbols: { kind: string; name: string; line: number; section?: string }[] }>(
      `/v1/projects/${projectId}/file/outline?path=${encodeURIComponent(path)}`,
    ),

  fileReferences: (projectId: string, path: string) =>
    request<{ path: string; entity: Record<string, unknown> | null; dependents: Record<string, unknown>[]; dependencies: Record<string, unknown>[] }>(
      `/v1/projects/${projectId}/file/references?path=${encodeURIComponent(path)}`,
    ),

  viewer: (projectId: string, path: string, theme?: string, refresh = false) => {
    const params = new URLSearchParams({ path });
    if (theme) params.set("theme", theme);
    if (refresh) params.set("refresh", "true");
    return request<ViewerResponse>(`/v1/projects/${projectId}/viewer?${params}`);
  },

  reindex: (projectId: string) =>
    request<{ file_count: number }>(`/v1/projects/${projectId}/reindex`, {
      method: "POST",
      body: JSON.stringify({ extra_ignore: [] }),
    }),

  estateStatus: (projectId: string) =>
    request<{
      entity_count: number;
      built: boolean;
      building: boolean;
      progress_pct: number;
      current_file: string;
      build_error: string;
      indexed_at?: string | null;
      unresolved_dependencies?: number | null;
    }>(`/v1/projects/${projectId}/estate/status`),

  entryProgram: (projectId: string) =>
    request<{ found: boolean; program: { id: string; kind: string; name: string; dependency_count: number } | null }>(
      `/v1/projects/${projectId}/estate/entry-program`,
    ),

  estateBuild: (projectId: string, force = false) =>
    request<{
      status: string;
      building: boolean;
      entity_count?: number;
      edge_count?: number;
      progress_pct?: number;
    }>(`/v1/projects/${projectId}/estate/build?force=${force}`, { method: "POST" }),

  estateEntities: (
    projectId: string,
    opts?: { offset?: number; limit?: number; kind?: string },
  ) => {
    const params = new URLSearchParams();
    if (opts?.offset != null) params.set("offset", String(opts.offset));
    if (opts?.limit != null) params.set("limit", String(opts.limit));
    if (opts?.kind) params.set("kind", opts.kind);
    const qs = params.toString();
    return request<{
      items: Record<string, unknown>[];
      total: number;
      offset: number;
      limit: number;
      truncated: boolean;
    }>(`/v1/projects/${projectId}/estate/entities${qs ? `?${qs}` : ""}`);
  },

  estateEdges: (
    projectId: string,
    opts?: { offset?: number; limit?: number; rel_type?: string },
  ) => {
    const params = new URLSearchParams();
    if (opts?.offset != null) params.set("offset", String(opts.offset));
    if (opts?.limit != null) params.set("limit", String(opts.limit));
    if (opts?.rel_type) params.set("rel_type", opts.rel_type);
    const qs = params.toString();
    return request<{
      items: Record<string, unknown>[];
      total: number;
      offset: number;
      limit: number;
      truncated: boolean;
    }>(`/v1/projects/${projectId}/estate/edges${qs ? `?${qs}` : ""}`);
  },

  chat: (projectId: string, message: string, history: { role: string; content: string }[], focus?: Record<string, string>) =>
    request<ChatResponse>(`/v1/projects/${projectId}/chat`, {
      method: "POST",
      body: JSON.stringify({ message, history, focus }),
    }),

  chatStream: async function* (
    projectId: string,
    message: string,
    history: { role: string; content: string }[],
    focus?: Record<string, string>,
  ): AsyncGenerator<{
    token?: string;
    done?: boolean;
    sources?: ChatResponse["sources"];
    actions?: { type: string; name: string }[];
    rag_mode?: string;
    answer_blocks?: AnswerBlock[];
    unverifiable_claims?: ChatResponse["unverifiable_claims"];
    evidence_count?: number;
  }> {
    const res = await request<{
      events: {
        token?: string;
        done?: boolean;
        sources?: ChatResponse["sources"];
        actions?: { type: string; name: string }[];
        rag_mode?: string;
        answer_blocks?: AnswerBlock[];
        unverifiable_claims?: ChatResponse["unverifiable_claims"];
        evidence_count?: number;
      }[];
    }>(
      `/v1/projects/${projectId}/chat/stream`,
      {
        method: "POST",
        body: JSON.stringify({ message, history, focus }),
      },
    );
    for (const event of res.events ?? []) {
      yield event;
    }
  },

  /** Streaming chat: Tauri events in full-local mode, HTTP otherwise. */
  chatStreamLive: async function* (
    projectId: string,
    message: string,
    history: { role: string; content: string }[],
    focus?: Record<string, string>,
  ): AsyncGenerator<{
    token?: string;
    done?: boolean;
    sources?: ChatResponse["sources"];
    actions?: { type: string; name: string }[];
    rag_mode?: string;
    answer_blocks?: AnswerBlock[];
    unverifiable_claims?: ChatResponse["unverifiable_claims"];
    evidence_count?: number;
  }> {
    const remoteUrl = resolveRemoteApiUrl();
    if (remoteUrl || !isTauri()) {
      yield* api.chatStream(projectId, message, history, focus);
      return;
    }

    const { invoke } = await import("@tauri-apps/api/core");
    const { listen } = await import("@tauri-apps/api/event");

    type ChatChunk = {
      token?: string;
      done?: boolean;
      sources?: ChatResponse["sources"];
      actions?: { type: string; name: string }[];
      rag_mode?: string;
      answer_blocks?: AnswerBlock[];
      unverifiable_claims?: ChatResponse["unverifiable_claims"];
      evidence_count?: number;
    };

    let done = false;
    let sawDone = false;
    const tokenQueue: ChatChunk[] = [];
    let resolveNext: (() => void) | null = null;

    const wakeWaiter = () => {
      if (resolveNext) {
        resolveNext();
        resolveNext = null;
      }
    };

    const unlistenToken = await listen("chat://token", (event: { payload: { token: string } }) => {
      const chunk: ChatChunk = { token: event.payload.token };
      tokenQueue.push(chunk);
      wakeWaiter();
    });

    const unlistenDone = await listen(
      "chat://done",
      (event: {
        payload: {
          done: boolean;
          sources?: ChatResponse["sources"];
          actions?: { type: string; name: string }[];
          rag_mode?: string;
          answer_blocks?: AnswerBlock[];
          unverifiable_claims?: ChatResponse["unverifiable_claims"];
          evidence_count?: number;
        };
      }) => {
        const chunk: ChatChunk = {
          done: true,
          sources: event.payload.sources,
          actions: event.payload.actions,
          rag_mode: event.payload.rag_mode,
          answer_blocks: event.payload.answer_blocks,
          unverifiable_claims: event.payload.unverifiable_claims,
          evidence_count: event.payload.evidence_count,
        };
        tokenQueue.push(chunk);
        sawDone = true;
        done = true;
        wakeWaiter();
      },
    );

    const invokePromise = invoke<{ events: ChatChunk[] }>("chat_stream_events", {
      projectId,
      message,
      history,
      focus,
    });

    invokePromise.catch(() => {}).finally(() => {
      done = true;
      wakeWaiter();
    });

    try {
      while (!done) {
        if (tokenQueue.length > 0) {
          yield tokenQueue.shift()!;
        } else {
          await new Promise<void>((resolve) => {
            resolveNext = resolve;
          });
        }
      }
      while (tokenQueue.length > 0) {
        yield tokenQueue.shift()!;
      }

      const result = await invokePromise;
      if (!sawDone) {
        for (const event of result?.events ?? []) {
          yield event;
        }
      }
    } finally {
      await unlistenToken();
      await unlistenDone();
    }
  },

  knowledgeInventory: (projectId: string) =>
    request<Record<string, unknown>>(`/v1/projects/${projectId}/knowledge/inventory`),

  ragStatus: (projectId: string) =>
    request<{
      vector_index_built: boolean;
      lexical_index_built?: boolean;
      semantic_index_built?: boolean;
      building: boolean;
      embeddings_available: boolean;
      graph_ready: boolean;
    }>(`/v1/projects/${projectId}/rag/status`),

  ragEnsure: (projectId: string, force = false) =>
    request<{
      status: string;
      vector_index_built: boolean;
      lexical_index_built?: boolean;
      semantic_index_built?: boolean;
      reason: string;
    }>(`/v1/projects/${projectId}/rag/ensure${force ? "?force=true" : ""}`, {
      method: "POST",
    }),

  knowledgeFeedback: (projectId: string) =>
    request<{ feedback: Record<string, unknown>[] }>(`/v1/projects/${projectId}/knowledge/feedback`),

  knowledgeApplyFeedback: (projectId: string, body: { action: string; payload: Record<string, unknown>; note?: string }) =>
    request<Record<string, unknown>>(`/v1/projects/${projectId}/knowledge/feedback`, {
      method: "POST",
      body: JSON.stringify(body),
    }),

  knowledgeNeo4jExport: (projectId: string) =>
    request<{ cypher: string; entity_count: number; edge_count: number }>(`/v1/projects/${projectId}/knowledge/neo4j-export`),

  searchBusinessLogic: (projectId: string, query: string, max_results = 10) =>
    requestWithTimeout<BusinessSearchResponse>(`/v1/projects/${projectId}/search_business_logic`, {
      method: "POST",
      body: JSON.stringify({ query, max_results }),
    }),

  findEntryPoints: (projectId: string, max_results = 20) =>
    request<Record<string, unknown>>(`/v1/projects/${projectId}/find_entry_points`, {
      method: "POST",
      body: JSON.stringify({ max_results }),
    }),

  impactAnalysis: (projectId: string, artifact_type: string, artifact_name: string, radius = 3) =>
    request<Record<string, unknown>>(`/v1/projects/${projectId}/impact_analysis`, {
      method: "POST",
      body: JSON.stringify({ artifact_type, artifact_name, radius }),
    }),

  fieldImpact: (projectId: string, copybook: string, field: string, radius = 3) =>
    request<Record<string, unknown>>(`/v1/projects/${projectId}/impact/field`, {
      method: "POST",
      body: JSON.stringify({ copybook, field, radius }),
    }),

  programJobs: (projectId: string, programName: string) =>
    request<{ program: string; jobs: Record<string, unknown>[]; count: number }>(
      `/v1/projects/${projectId}/programs/${encodeURIComponent(programName)}/jobs`,
    ),

  datasetLineage: (projectId: string, dsn: string) =>
    request<Record<string, unknown>>(
      `/v1/projects/${projectId}/datasets/${encodeURIComponent(dsn)}/lineage`,
    ),

  analyzeDeadCode: (projectId: string) =>
    request<Record<string, unknown>>(`/v1/projects/${projectId}/analyze/dead-code`, {
      method: "POST",
      body: JSON.stringify({}),
    }),

  analyzeClones: (projectId: string) =>
    request<Record<string, unknown>>(`/v1/projects/${projectId}/analyze/clones`, {
      method: "POST",
      body: JSON.stringify({}),
    }),

  federatedSearch: (q: string, projectId?: string) => {
    const params = new URLSearchParams({ q });
    if (projectId) params.set("project_id", projectId);
    return request<{
      repos: { projectId: string; results: Record<string, unknown>[] }[];
      note: string;
      q: string;
    }>(`/v1/search/federated?${params}`);
  },

  estateGraph: (projectId: string, limit = 300) =>
    request<{ entities: Record<string, unknown>[]; edges: Record<string, unknown>[]; total_entities: number }>(
      `/v1/projects/${projectId}/estate/graph?limit=${limit}`,
    ),

  entity: (projectId: string, type: string, name: string) =>
    request<{
      entity: Record<string, unknown>;
      dependencies: Record<string, unknown>[];
      dependents: Record<string, unknown>[];
    }>(`/v1/projects/${projectId}/entity?type=${encodeURIComponent(type)}&name=${encodeURIComponent(name)}`),

  dashboard: (projectId: string) =>
    request<Record<string, unknown>>(`/v1/projects/${projectId}/dashboard`),

  dependencySubgraph: (
    projectId: string,
    centerKind: string,
    centerName: string,
    depth = 2,
    opts?: {
      maxNodes?: number;
      kindFilter?: string[];
      expandMode?: "seed" | "expand" | "global";
      visible?: string[];
      budget?: number;
      projection?: "guide" | "expert" | "io";
      pinned?: string[];
      expandFrom?: string;
    },
  ) => {
    const params = new URLSearchParams({
      center_kind: centerKind,
      center_name: centerName,
      depth: String(depth),
    });
    if (opts?.maxNodes) params.set("max_nodes", String(opts.maxNodes));
    if (opts?.kindFilter?.length) params.set("kind_filter", opts.kindFilter.join(","));
    if (opts?.expandMode) params.set("expand_mode", opts.expandMode);
    if (opts?.visible?.length) params.set("visible", opts.visible.join(","));
    if (opts?.budget != null) params.set("budget", String(opts.budget));
    if (opts?.projection) params.set("projection", opts.projection);
    if (opts?.pinned?.length) params.set("pinned", opts.pinned.join(","));
    if (opts?.expandFrom) params.set("expand_from", opts.expandFrom);
    return request<SubgraphResponse>(`/v1/projects/${projectId}/dependency/subgraph?${params}`);
  },

  programIntelligence: (projectId: string, kind: string, name: string) =>
    request<Record<string, unknown>>(
      `/v1/projects/${projectId}/program/intelligence?kind=${encodeURIComponent(kind)}&name=${encodeURIComponent(name)}`,
    ),

  jobsExplorer: (projectId: string) =>
    request<{ jobs: Record<string, unknown>[]; pipeline: Record<string, number>; total: number }>(
      `/v1/projects/${projectId}/jobs/explorer`,
    ),

  jobSpool: (projectId: string, jobId: string) =>
    request<{ job_id: string; sections: { id: string; title: string; lines: string[] }[]; full_text: string }>(
      `/v1/projects/${projectId}/jobs/${encodeURIComponent(jobId)}/spool`,
    ),

  jobRerun: (projectId: string, jobId: string) =>
    request<{ job_id: string; new_job_id: string; status: string; message: string }>(
      `/v1/projects/${projectId}/jobs/${encodeURIComponent(jobId)}/rerun`,
      { method: "POST" },
    ),

  connectionConnect: (connectionId: string) =>
    request<{ id: string; status: string; message: string; last_tested: string }>(
      `/v1/projects/connections/${encodeURIComponent(connectionId)}/connect`,
      { method: "POST" },
    ),

  datasetsExplorer: (projectId: string) =>
    request<{ groups: { library: string; items: { id: string; name: string; kind: string; path?: string; source_files?: string[] }[] }[]; total: number }>(
      `/v1/projects/${projectId}/datasets/explorer`,
    ),

  datasetDetail: (projectId: string, datasetName: string) =>
    request<{
      entity: Record<string, unknown>;
      properties: Record<string, unknown>;
      dependents: { id: string; name: string; kind: string; rel_type: string; source_file?: string; line?: number }[];
      dependencies: { id: string; name: string; kind: string; rel_type: string; source_file?: string; line?: number }[];
      jcl_files: string[];
      usage_count: number;
      local_file?: string | null;
    }>(`/v1/projects/${projectId}/datasets/${encodeURIComponent(datasetName)}/detail`),

  connections: () =>
    request<{ connections: Record<string, unknown>[] }>("/v1/projects/connections"),

  buildSemanticIr: (projectId: string) =>
    request<{ ir_count: number }>(`/v1/projects/${projectId}/build_semantic_ir`, { method: "POST" }),

  jobsSubmit: (_programName?: string): Promise<{ job_id: string }> =>
    Promise.reject(
      new Error("Job submit is disabled until a live JES runtime is configured. Use Job Explorer for estate-indexed jobs."),
    ),

  datasetPermissions: (projectId: string, datasetName: string) =>
    request<{ dataset: string; label: string; entries: { principal: string; access: string }[] }>(
      `/v1/projects/${projectId}/datasets/${encodeURIComponent(datasetName)}/permissions`,
    ),

  terminalConnect: (host: string, port: number, user: string, password?: string, ftpPort?: number) =>
    request<{ status: string; connected?: boolean }>("/terminal/connect", {
      method: "POST",
      body: JSON.stringify({ host, port, user, password, ftp_port: ftpPort }),
    }),

  terminalFtpConnect: (user: string, password: string) =>
    request<{ status: string }>("/terminal/ftp-connect", {
      method: "POST",
      body: JSON.stringify({ user, password }),
    }),

  /** Deferred: live FTP dataset browse — use datasetsExplorer for estate-indexed datasets. */
  datasetsList: (_patterns?: string[]) =>
    Promise.reject(new Error("Top-level /datasets mock browse is removed. Use Datasets explorer (estate-indexed).")),

  datasetMembers: (_datasetName: string) =>
    Promise.reject(new Error("Top-level /datasets members mock is removed. Use Datasets explorer.")),

  datasetRead: (_datasetName: string) =>
    Promise.reject(new Error("Top-level /datasets read mock is removed. Use Datasets explorer.")),

  terminalDisconnect: () =>
    request<{ status: string }>("/terminal/disconnect", { method: "POST" }),

  terminalStatus: () =>
    request<{ connected: boolean; host: string; port: number; user: string; session_name?: string }>(
      "/terminal/status",
      { method: "POST" },
    ),

  terminalScreen: () =>
    request<{
      text: string[];
      ansi?: string[];
      cursor_row: number;
      cursor_col: number;
      keyboard_locked?: boolean;
      can_accept_input?: boolean;
      size?: number[];
      input_fields?: Array<{ row: number; col: number; length: number; value: string; hidden?: boolean }>;
    }>("/terminal/screen", { method: "POST" }),

  /** Local-only 3270 editing (typing, arrows, tab) — does not transmit to the host. */
  terminalInput: (text: string) =>
    request<{
      text: string[];
      ansi?: string[];
      cursor_row: number;
      cursor_col: number;
      keyboard_locked?: boolean;
      can_accept_input?: boolean;
      size?: number[];
      input_fields?: Array<{ row: number; col: number; length: number; value: string; hidden?: boolean }>;
    }>("/terminal/input", {
      method: "POST",
      body: JSON.stringify({ text }),
    }),

  terminalCursor: (row: number, col: number) =>
    request<{
      text: string[];
      ansi?: string[];
      cursor_row: number;
      cursor_col: number;
      keyboard_locked?: boolean;
      can_accept_input?: boolean;
      size?: number[];
      input_fields?: Array<{ row: number; col: number; length: number; value: string; hidden?: boolean }>;
    }>("/terminal/cursor", {
      method: "POST",
      body: JSON.stringify({ row, col }),
    }),

  /** Transmit an AID key (Enter, PF, PA, Clear) — returns immediately; poll screen while keyboard_locked. */
  terminalAid: (text: string) =>
    request<{
      text: string[];
      ansi?: string[];
      cursor_row: number;
      cursor_col: number;
      keyboard_locked?: boolean;
      can_accept_input?: boolean;
      size?: number[];
      input_fields?: Array<{ row: number; col: number; length: number; value: string; hidden?: boolean }>;
    }>("/terminal/aid", {
      method: "POST",
      body: JSON.stringify({ text }),
    }),

  /** Transmit field values + AID (Hopper/tnz eraseeof semantics). */
  terminalSendFields: (
    fields: Array<{ row: number; col: number; value: string }>,
    aid: string,
    cursor?: { row: number; col: number },
  ) =>
    request<{
      text: string[];
      ansi?: string[];
      cursor_row: number;
      cursor_col: number;
      keyboard_locked?: boolean;
      can_accept_input?: boolean;
    }>("/terminal/send-fields", {
      method: "POST",
      body: JSON.stringify({
        fields,
        aid,
        ...(cursor ? { cursor_row: cursor.row, cursor_col: cursor.col } : {}),
      }),
    }),

  /** @deprecated Use terminalInput (local) or terminalAid (transmit). */
  terminalSend: (text: string) =>
    request<{
      text: string[];
      ansi?: string[];
      cursor_row: number;
      cursor_col: number;
      size?: number[];
      input_fields?: Array<{ row: number; col: number; length: number; value: string; hidden?: boolean }>;
    }>("/terminal/send", {
      method: "POST",
      body: JSON.stringify({ text }),
    }),

  /** Automatic TSO logon (userid + password, uses LOGON user RECONNECT when session in use). */
  terminalLogon: (user?: string, password?: string) =>
    request<{
      text: string[];
      cursor_row: number;
      cursor_col: number;
      keyboard_locked?: boolean;
    }>("/terminal/logon", {
      method: "POST",
      body: JSON.stringify({ user, password }),
    }),

  /** TN3270 debug commands — enable, screen, cursor, validate, logs, history, replay/* */
  terminalDebug: (command: string, body?: Record<string, unknown>) =>
    request<Record<string, unknown>>(`/terminal/debug/${command}`, {
      method: "POST",
      body: JSON.stringify(body ?? {}),
    }),

  memoryStatus: (projectId: string) =>
    request<{
      ready: boolean;
      db_path: string;
      migration_version: number | null;
      run_count: number;
      artifact_count: number;
      fact_count: number;
      reuse_entry_count: number;
      facts_by_status?: Record<string, number>;
    }>(`/v1/projects/${projectId}/memory/status`),

  memoryRuns: (projectId: string, params?: { limit?: number }) =>
    request<{
      runs: { execution_id: string; plan_hash: string; created_at: string }[];
    }>(
      `/v1/projects/${projectId}/memory/runs${params?.limit ? `?limit=${params.limit}` : ""}`,
    ),

  memoryArtifacts: (projectId: string, params?: { limit?: number; q?: string }) => {
    const search = new URLSearchParams();
    if (params?.limit) search.set("limit", String(params.limit));
    if (params?.q) search.set("q", params.q);
    const qs = search.toString();
    return request<{
      artifacts: {
        artifact_id: string;
        execution_id: string;
        artifact_type: string;
        content_hash: string;
        created_at: string;
      }[];
    }>(`/v1/projects/${projectId}/memory/artifacts${qs ? `?${qs}` : ""}`);
  },

  memoryMetrics: (projectId: string) =>
    request<{
      reuse: {
        execution_state: string;
        tasks_reused: number;
        tasks_executed: number;
        tasks_skipped: number;
        fingerprint_misses: number;
        cache_hits: number;
        artifacts_loaded: number;
        stages_executed: number;
        execution_id?: string | null;
      };
      totals: { runs: number; artifacts: number; reuse_entries: number };
    }>(`/v1/projects/${projectId}/memory/metrics`),

  memorySettings: (projectId: string) =>
    request<{ db_path: string; reuse_enabled: boolean }>(
      `/v1/projects/${projectId}/memory/settings`,
    ),

  memoryClearReuse: (projectId: string) =>
    request<{ cleared: number }>(`/v1/projects/${projectId}/memory/clear-reuse`, {
      method: "POST",
      body: JSON.stringify({}),
    }),

  agentsExecute: (
    projectId: string,
    body: { capability: string; query?: string; input?: Record<string, unknown> },
  ) =>
    request<{
      state: string;
      completed: boolean;
      execution_id: string;
      artifact_keys: string[];
      artifacts?: Record<string, unknown>;
      reuse: {
        tasks_reused: number;
        tasks_executed: number;
        tasks_skipped: number;
        fingerprint_misses: number;
        lookup_latency_ms: number;
      };
      metrics: {
        cache_hits: number;
        artifacts_loaded: number;
        stages_executed: number;
      };
    }>(`/v1/projects/${projectId}/agents/execute`, {
      method: "POST",
      body: JSON.stringify(body),
    }),

  listInvestigations: (projectId: string) =>
    request<{ investigations: InvestigationRecord[] }>(
      `/v1/projects/${projectId}/investigations`,
    ),

  getInvestigation: (projectId: string, investigationId: string) =>
    request<InvestigationRecord>(
      `/v1/projects/${projectId}/investigations/${encodeURIComponent(investigationId)}`,
    ),

  saveInvestigation: (
    projectId: string,
    body: {
      id?: string;
      title?: string;
      query?: string;
      narrative?: string;
      messages?: unknown;
      sources?: unknown;
      answer_blocks?: unknown;
      unverifiable_claims?: unknown;
      evidence_count?: number;
      agent_artifacts?: unknown;
      fingerprint?: string;
    },
  ) =>
    request<InvestigationRecord>(`/v1/projects/${projectId}/investigations`, {
      method: "POST",
      body: JSON.stringify(body),
    }),

  deleteInvestigation: (projectId: string, investigationId: string) =>
    request<{ deleted: boolean; id: string }>(
      `/v1/projects/${projectId}/investigations/${encodeURIComponent(investigationId)}`,
      { method: "DELETE" },
    ),

  exportInvestigation: (projectId: string, investigationId: string) =>
    request<{ markdown: string; filename: string }>(
      `/v1/projects/${projectId}/investigations/${encodeURIComponent(investigationId)}/export`,
    ),
};

function formatInvokeError(error: unknown): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  return "Failed to contact backend service.";
}

export async function checkBackendReady(): Promise<void> {
  const remoteUrl = resolveRemoteApiUrl();
  if (remoteUrl) {
    const token = resolveAuthToken();
    await requestRemote<{ status: string }>(remoteUrl, "/health", { method: "GET" }, token);
    return;
  }

  if (!isTauri()) {
    throw new ApiError(
      "Backend requires the Reliq desktop app or a configured RELIQ Server URL.",
      503,
    );
  }

  try {
    await invoke<string>("health_check");
    return;
  } catch (error) {
    console.warn("[checkBackendReady] health_check failed, falling back to /health:", formatInvokeError(error));
  }

  await api.health();
}

export interface BackendWaitResult {
  ready: boolean;
  error?: string;
}

export async function waitForBackendDetailed(
  maxAttempts = 40,
  intervalMs = 500,
): Promise<BackendWaitResult> {
  let lastError = "Backend not reachable";

  for (let i = 0; i < maxAttempts; i++) {
    try {
      await checkBackendReady();
      return { ready: true };
    } catch (error) {
      lastError = formatInvokeError(error);
      console.error(`[waitForBackend] attempt ${i + 1}/${maxAttempts}: ${lastError}`);
      await new Promise((r) => setTimeout(r, intervalMs));
    }
  }

  return { ready: false, error: lastError };
}

export async function waitForBackend(maxAttempts = 40, intervalMs = 500): Promise<boolean> {
  const result = await waitForBackendDetailed(maxAttempts, intervalMs);
  return result.ready;
}
