import { invoke } from "@tauri-apps/api/core";

const BASE = import.meta.env.VITE_API_URL || "http://127.0.0.1:8787";

export class ApiError extends Error {
  constructor(
    message: string,
    public status: number,
  ) {
    super(message);
  }
}

async function request<T>(path: string, init?: RequestInit): Promise<T> {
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
    return res;
  } catch (error) {
    throw new ApiError(
      typeof error === "string" 
        ? error 
        : error instanceof Error 
          ? error.message 
          : "Failed to contact backend service.", 
      500
    );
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
}

export interface ViewerResponse {
  path: string;
  kind: "cobol" | "jcl" | "generic";
  html: string;
}

export interface ChatResponse {
  answer: string;
  sources: { kind: string; label: string; detail: string }[];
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
}

export interface SubgraphResponse {
  center: { id: string; kind: string; name: string; health: string; dependency_count: number; modified?: string | null } | null;
  nodes: SubgraphNode[];
  edges: { from: string; to: string; rel_type: string; label: string }[];
  groups: { kind: string; count: number; status: string; items: SubgraphNode[] }[];
  error?: string;
}

export const api = {
  health: () => request<{ status: string }>("/health"),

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

  viewer: (projectId: string, path: string) =>
    request<ViewerResponse>(`/v1/projects/${projectId}/viewer?path=${encodeURIComponent(path)}`),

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
  ): AsyncGenerator<{ token?: string; done?: boolean; sources?: ChatResponse["sources"]; actions?: { type: string; name: string }[] }> {
    const res = await fetch(`${BASE}/v1/projects/${projectId}/chat/stream`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ message, history, focus }),
    });
    if (!res.ok) throw new ApiError(await res.text(), res.status);
    const reader = res.body?.getReader();
    if (!reader) return;
    const decoder = new TextDecoder();
    let buffer = "";
    while (true) {
      const { done, value } = await reader.read();
      if (done) break;
      buffer += decoder.decode(value, { stream: true });
      const lines = buffer.split("\n");
      buffer = lines.pop() ?? "";
      for (const line of lines) {
        if (!line.startsWith("data: ")) continue;
        try {
          yield JSON.parse(line.slice(6)) as { token?: string; done?: boolean; sources?: ChatResponse["sources"]; actions?: { type: string; name: string }[] };
        } catch {
          /* skip */
        }
      }
    }
  },

  knowledgeInventory: (projectId: string) =>
    request<Record<string, unknown>>(`/v1/projects/${projectId}/knowledge/inventory`),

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
    request<Record<string, unknown>>(`/v1/projects/${projectId}/search_business_logic`, {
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

  estateGraph: (projectId: string, limit = 300) =>
    request<{ entities: Record<string, unknown>[]; edges: Record<string, unknown>[]; total_entities: number }>(
      `/v1/projects/${projectId}/estate/graph?limit=${limit}`,
    ),

  dashboard: (projectId: string) =>
    request<Record<string, unknown>>(`/v1/projects/${projectId}/dashboard`),

  dependencySubgraph: (
    projectId: string,
    centerKind: string,
    centerName: string,
    depth = 2,
    opts?: { maxNodes?: number; kindFilter?: string[] },
  ) => {
    const params = new URLSearchParams({
      center_kind: centerKind,
      center_name: centerName,
      depth: String(depth),
    });
    if (opts?.maxNodes) params.set("max_nodes", String(opts.maxNodes));
    if (opts?.kindFilter?.length) params.set("kind_filter", opts.kindFilter.join(","));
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
    request<{ groups: { library: string; items: { id: string; name: string; kind: string; path?: string }[] }[]; total: number }>(
      `/v1/projects/${projectId}/datasets/explorer`,
    ),

  connections: () =>
    request<{ connections: Record<string, unknown>[] }>("/v1/projects/connections"),

  buildSemanticIr: (projectId: string) =>
    request<{ ir_count: number }>(`/v1/projects/${projectId}/build_semantic_ir`, { method: "POST" }),
};

export async function waitForBackend(maxAttempts = 40, intervalMs = 500): Promise<boolean> {
  for (let i = 0; i < maxAttempts; i++) {
    try {
      await api.health();
      return true;
    } catch {
      await new Promise((r) => setTimeout(r, intervalMs));
    }
  }
  return false;
}
