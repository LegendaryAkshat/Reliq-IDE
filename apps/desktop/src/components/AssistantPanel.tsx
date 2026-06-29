import { Send, Sparkles } from "lucide-react";
import { useState } from "react";
import { api } from "@/api/client";
import { cn } from "@/lib/utils";
import { useWorkspaceStore } from "@/stores/workspaceStore";

interface Message {
  role: "user" | "assistant";
  content: string;
}

export function AssistantPanel() {
  const projectId = useWorkspaceStore((s) => s.projectId);
  const activePath = useWorkspaceStore((s) => s.activeTabPath);
  const openTabs = useWorkspaceStore((s) => s.openTabs);
  const [messages, setMessages] = useState<Message[]>([]);
  const [input, setInput] = useState("");
  const [loading, setLoading] = useState(false);

  const activeTab = openTabs.find((t) => t.path === activePath);
  const focus = activeTab
    ? {
        path: activeTab.path,
        name: activeTab.name,
        ext: activeTab.ext,
        program_name: activeTab.name.replace(/\.[^.]+$/, "").toUpperCase(),
      }
    : undefined;

  async function send() {
    if (!input.trim() || !projectId || loading) return;
    const userMsg = input.trim();
    setInput("");
    const nextHistory = [...messages, { role: "user" as const, content: userMsg }];
    setMessages(nextHistory);
    setLoading(true);
    try {
      const res = await api.chat(
        projectId,
        userMsg,
        messages.map((m) => ({ role: m.role, content: m.content })),
        focus,
      );
      setMessages([...nextHistory, { role: "assistant", content: res.answer }]);
    } catch (e) {
      setMessages([
        ...nextHistory,
        { role: "assistant", content: `Error: ${e instanceof Error ? e.message : "Unknown"}` },
      ]);
    } finally {
      setLoading(false);
    }
  }

  return (
    <aside className="flex w-80 flex-col border-l border-cx-border bg-cx-surface glass-panel animate-fade-in">
      <div className="flex items-center gap-2 border-b border-cx-border px-4 py-3">
        <Sparkles size={18} className="text-cx-accent" />
        <h2 className="font-semibold text-sm">AI Assistant</h2>
      </div>
      {activeTab && (
        <p className="border-b border-cx-border px-4 py-2 text-xs text-cx-muted truncate">
          Focus: {activeTab.name}
        </p>
      )}
      <div className="flex-1 overflow-auto p-3 space-y-3">
        {messages.length === 0 && (
          <p className="text-sm text-cx-muted leading-relaxed">
            Ask about programs, copybooks, dependencies, or business logic in your estate.
          </p>
        )}
        {messages.map((m, i) => (
          <div
            key={i}
            className={cn(
              "rounded-lg px-3 py-2 text-sm leading-relaxed",
              m.role === "user" ? "bg-cx-accent/15 ml-4" : "bg-cx-raised mr-2",
            )}
          >
            {m.content}
          </div>
        ))}
        {loading && <p className="text-xs text-cx-muted animate-pulse">Thinking…</p>}
      </div>
      <div className="border-t border-cx-border p-3">
        <div className="flex gap-2">
          <input
            value={input}
            onChange={(e) => setInput(e.target.value)}
            onKeyDown={(e) => e.key === "Enter" && !e.shiftKey && send()}
            placeholder="Ask about this codebase…"
            className="flex-1 rounded-lg border border-cx-border bg-cx-bg px-3 py-2 text-sm outline-none focus:border-cx-accent"
          />
          <button
            type="button"
            onClick={send}
            disabled={loading}
            className="rounded-lg bg-cx-accent px-3 py-2 text-cx-bg hover:opacity-90 disabled:opacity-50"
          >
            <Send size={16} />
          </button>
        </div>
      </div>
    </aside>
  );
}
