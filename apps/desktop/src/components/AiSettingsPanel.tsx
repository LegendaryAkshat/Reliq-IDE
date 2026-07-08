import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { ChevronDown, ChevronRight, ExternalLink, Loader2 } from "lucide-react";
import { useEffect, useState } from "react";

import { api, type AiProviderId } from "@/api/client";
import { Button } from "@/design-system/Button";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/design-system/Select";
import { StatusChip } from "@/design-system/StatusChip";
import { cn } from "@/lib/utils";
import { showToast } from "@/lib/toast";
import { useWorkspaceStore } from "@/stores/workspaceStore";

const PROVIDER_DEFAULTS: Record<AiProviderId, { chat_model: string; embedding_model: string; base_url: string }> = {
  openai: { chat_model: "gpt-4o-mini", embedding_model: "text-embedding-3-small", base_url: "https://api.openai.com/v1" },
  anthropic: { chat_model: "claude-3-5-haiku-latest", embedding_model: "", base_url: "https://api.anthropic.com" },
  openrouter: { chat_model: "openai/gpt-4o-mini", embedding_model: "openai/text-embedding-3-small", base_url: "https://openrouter.ai/api/v1" },
  azure_openai: { chat_model: "", embedding_model: "text-embedding-3-small", base_url: "" },
  custom: { chat_model: "", embedding_model: "", base_url: "" },
};

const PROVIDERS: { id: AiProviderId; label: string; hint: string }[] = [
  { id: "openai", label: "OpenAI", hint: "GPT models with semantic search" },
  { id: "anthropic", label: "Anthropic", hint: "Claude — chat only; graph search still works" },
  { id: "openrouter", label: "OpenRouter", hint: "One key for many models" },
  { id: "azure_openai", label: "Azure OpenAI", hint: "Enterprise Azure deployment" },
  { id: "custom", label: "Custom", hint: "Ollama, Groq, or any OpenAI-compatible API" },
];

interface AiSettingsPanelProps {
  inventory?: {
    stats?: Record<string, unknown>;
    file_count?: number;
    edge_count?: number;
    vector_index_built?: boolean;
  };
}

export function AiSettingsPanel({ inventory }: AiSettingsPanelProps) {
  const queryClient = useQueryClient();
  const projectId = useWorkspaceStore((s) => s.projectId);
  const setActiveWorkspace = useWorkspaceStore((s) => s.setActiveWorkspace);
  const [advancedOpen, setAdvancedOpen] = useState(false);
  const [provider, setProvider] = useState<AiProviderId>("openai");
  const [apiKey, setApiKey] = useState("");
  const [chatModel, setChatModel] = useState("");
  const [embeddingModel, setEmbeddingModel] = useState("");
  const [baseUrl, setBaseUrl] = useState("");
  const [azureDeployment, setAzureDeployment] = useState("");

  const { data: settings, isLoading } = useQuery({
    queryKey: ["ai-settings"],
    queryFn: () => api.getAiSettings(),
  });

  useEffect(() => {
    if (!settings) return;
    setProvider(settings.provider);
    setChatModel(settings.chat_model);
    setEmbeddingModel(settings.embedding_model ?? "");
    setBaseUrl(settings.base_url ?? "");
    setAzureDeployment(settings.azure_deployment ?? "");
    if (!apiKey) setApiKey(settings.api_key_set ? settings.api_key_masked : "");
  }, [settings, apiKey]);

  const saveMutation = useMutation({
    mutationFn: () =>
      api.saveAiSettings({
        provider,
        api_key: apiKey,
        chat_model: chatModel,
        embedding_model: embeddingModel,
        base_url: baseUrl,
        azure_deployment: azureDeployment,
      }),
    onSuccess: (saved) => {
      queryClient.setQueryData(["ai-settings"], saved);
      queryClient.invalidateQueries({ queryKey: ["health"] });
      setApiKey(saved.api_key_masked);
      showToast("AI settings saved", "success");
    },
    onError: (e: Error) => showToast(e.message || "Failed to save settings", "error"),
  });

  const testMutation = useMutation({
    mutationFn: () =>
      api.testAiSettings({
        provider,
        api_key: apiKey,
        chat_model: chatModel,
        embedding_model: embeddingModel,
        base_url: baseUrl,
        azure_deployment: azureDeployment,
      }),
    onSuccess: () => showToast("Connection successful", "success"),
    onError: (e: Error) => showToast(e.message || "Connection failed", "error"),
  });

  const clearMutation = useMutation({
    mutationFn: () => api.saveAiSettings({ clear_key: true }),
    onSuccess: (saved) => {
      queryClient.setQueryData(["ai-settings"], saved);
      queryClient.invalidateQueries({ queryKey: ["health"] });
      setApiKey("");
      showToast("API key cleared", "success");
    },
  });

  const rebuildRagMutation = useMutation({
    mutationFn: () => api.ragEnsure(projectId!, true),
    onSuccess: (result) => {
      queryClient.invalidateQueries({ queryKey: ["rag-status", projectId] });
      queryClient.invalidateQueries({ queryKey: ["knowledge-inventory", projectId] });
      showToast(
        result.status === "building" ? "Vector index rebuild started" : `Vector index: ${result.status}`,
        "success",
      );
    },
    onError: (e: Error) => showToast(e.message || "Rebuild failed", "error"),
  });

  if (isLoading && !settings) {
    return (
      <div className="flex items-center gap-2 text-sm text-cx-muted">
        <Loader2 className="animate-spin" size={16} />
        Loading AI settings…
      </div>
    );
  }

  const configured = settings?.configured ?? false;
  const selectedProvider = PROVIDERS.find((p) => p.id === provider);

  return (
    <div className="space-y-5 text-sm">
      <div>
        <h3 className="text-base font-semibold text-cx-text">AI Assistant</h3>
        <p className="mt-1 text-xs text-cx-muted">
          Add any supported provider for natural-language answers in Investigation. Everything else works from the estate graph without a key.
        </p>
      </div>

      <div className="space-y-4 rounded-xl border border-overlay bg-surface-card p-4 shadow-elevation-1">
        <div className="flex items-center justify-between gap-3">
          <span className="text-[11px] font-semibold uppercase tracking-wider text-cx-muted">Status</span>
          <StatusChip
            status={configured ? "healthy" : "warning"}
            label={configured ? `Ready — ${settings?.provider_label ?? "AI"}` : "Not configured"}
          />
        </div>

        <label className="block space-y-1.5">
          <span className="text-xs font-medium text-cx-muted">Provider</span>
          <Select
            value={provider}
            onValueChange={(next) => {
              const id = next as AiProviderId;
              setProvider(id);
              const defaults = PROVIDER_DEFAULTS[id];
              setChatModel(defaults.chat_model);
              setEmbeddingModel(defaults.embedding_model);
              setBaseUrl(defaults.base_url);
            }}
          >
            <SelectTrigger className="w-full">
              <SelectValue placeholder="Select provider" />
            </SelectTrigger>
            <SelectContent>
              {PROVIDERS.map((p) => (
                <SelectItem key={p.id} value={p.id}>
                  {p.label}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
          {selectedProvider && <p className="text-[11px] text-cx-muted">{selectedProvider.hint}</p>}
        </label>

        <label className="block space-y-1.5">
          <span className="text-xs font-medium text-cx-muted">API Key</span>
          <div className="flex gap-2">
            <input
              type="password"
              value={apiKey}
              onChange={(e) => setApiKey(e.target.value)}
              placeholder={settings?.api_key_set ? "Replace key…" : "Paste your API key"}
              className="input-premium min-w-0 flex-1"
              autoComplete="off"
            />
            <Button
              variant="secondary"
              size="sm"
              onClick={() => testMutation.mutate()}
              disabled={testMutation.isPending || !apiKey.trim()}
            >
              {testMutation.isPending ? <Loader2 className="animate-spin" size={14} /> : "Test"}
            </Button>
          </div>
        </label>

        <button
          type="button"
          onClick={() => setAdvancedOpen((v) => !v)}
          className="flex w-full items-center gap-2 text-left text-xs font-medium text-cx-muted hover:text-cx-text"
        >
          {advancedOpen ? <ChevronDown size={14} /> : <ChevronRight size={14} />}
          Advanced (models &amp; endpoint)
        </button>

        {advancedOpen && (
          <div className="space-y-3 border-t border-overlay pt-3">
            <label className="block space-y-1">
              <span className="text-xs text-cx-muted">Chat model</span>
              <input value={chatModel} onChange={(e) => setChatModel(e.target.value)} className="input-premium w-full font-mono text-xs" />
            </label>
            {provider !== "anthropic" && (
              <label className="block space-y-1">
                <span className="text-xs text-cx-muted">Embedding model (semantic search)</span>
                <input value={embeddingModel} onChange={(e) => setEmbeddingModel(e.target.value)} className="input-premium w-full font-mono text-xs" />
              </label>
            )}
            {(provider === "azure_openai" || provider === "custom") && (
              <>
                <label className="block space-y-1">
                  <span className="text-xs text-cx-muted">Base URL</span>
                  <input value={baseUrl} onChange={(e) => setBaseUrl(e.target.value)} className="input-premium w-full font-mono text-xs" placeholder="https://…" />
                </label>
                {provider === "azure_openai" && (
                  <label className="block space-y-1">
                    <span className="text-xs text-cx-muted">Azure deployment name</span>
                    <input value={azureDeployment} onChange={(e) => setAzureDeployment(e.target.value)} className="input-premium w-full font-mono text-xs" />
                  </label>
                )}
              </>
            )}
          </div>
        )}

        <div className="flex flex-wrap gap-2 pt-1">
          <Button variant="primary" size="sm" onClick={() => saveMutation.mutate()} disabled={saveMutation.isPending}>
            {saveMutation.isPending ? <Loader2 className="animate-spin" size={14} /> : "Save"}
          </Button>
          {settings?.api_key_set && (
            <Button variant="ghost" size="sm" onClick={() => clearMutation.mutate()} disabled={clearMutation.isPending}>
              Clear key
            </Button>
          )}
          {configured && (
            <Button variant="secondary" size="sm" className="gap-1.5" onClick={() => setActiveWorkspace("investigation")}>
              Open AI Investigation
              <ExternalLink size={12} />
            </Button>
          )}
        </div>
      </div>

      <div className="rounded-lg border border-overlay bg-overlay-subtle px-4 py-3">
        <p className="text-[11px] font-semibold uppercase tracking-wider text-cx-muted mb-1.5">Works without a key</p>
        <p className="text-xs leading-relaxed text-cx-muted">
          Dependency maps, program summaries, business search, and impact analysis use the indexed estate graph — no API key required.
        </p>
      </div>

      {inventory && (
        <div className="rounded-lg border border-overlay bg-overlay-subtle px-4 py-3">
          <p className="text-[11px] font-semibold uppercase tracking-wider text-cx-muted mb-2">Knowledge base</p>
          <p className="text-xs text-cx-muted">
            Entities: {String(inventory.stats?.entity_count ?? "—")} · Files: {String(inventory.file_count ?? "—")} · Edges:{" "}
            {String(inventory.edge_count ?? "—")}
          </p>
          <p className={cn("mt-2 text-xs", inventory.vector_index_built ? "text-cx-success" : "text-cx-muted")}>
            Vector index: {inventory.vector_index_built ? "Built — semantic search enabled" : "Not built — configure embeddings and rebuild"}
          </p>
          {projectId && settings?.embeddings_available && (
            <Button
              variant="secondary"
              size="sm"
              className="mt-3"
              onClick={() => rebuildRagMutation.mutate()}
              disabled={rebuildRagMutation.isPending}
            >
              {rebuildRagMutation.isPending ? <Loader2 className="animate-spin" size={14} /> : "Rebuild vector index"}
            </Button>
          )}
        </div>
      )}
    </div>
  );
}
