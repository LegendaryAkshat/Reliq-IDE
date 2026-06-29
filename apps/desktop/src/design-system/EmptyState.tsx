import { Sparkles } from "lucide-react";
import { cn } from "@/lib/utils";
import type { ReactNode } from "react";
import { Button } from "./Button";

interface EmptyStateProps {
  title: string;
  description?: string;
  icon?: ReactNode;
  actions?: ReactNode;
  aiSuggestions?: string[];
  onSuggestionClick?: (suggestion: string) => void;
  className?: string;
}

export function EmptyState({ title, description, icon, actions, aiSuggestions, onSuggestionClick, className }: EmptyStateProps) {
  return (
    <div className={cn("flex flex-col items-center justify-center px-6 py-12 text-center animate-fade-in", className)}>
      <div className="mb-4 flex h-16 w-16 items-center justify-center rounded-2xl border border-white/5 bg-surface-card shadow-elevation-2">
        {icon ?? <Sparkles size={28} className="text-interactive/40" />}
      </div>
      <h3 className="text-lg font-semibold tracking-tight text-cx-text">{title}</h3>
      {description && <p className="mt-2 max-w-sm text-sm text-cx-muted">{description}</p>}
      {actions && <div className="mt-6 flex flex-wrap items-center justify-center gap-2">{actions}</div>}
      {aiSuggestions && aiSuggestions.length > 0 && (
        <div className="mt-8 w-full max-w-md rounded-xl border border-interactive/15 bg-interactive/[0.04] p-4 text-left">
          <div className="mb-2 flex items-center gap-1.5 section-label">
            <Sparkles size={12} /> AI Suggestions
          </div>
          <ul className="space-y-1.5">
            {aiSuggestions.map((s) => (
              <li key={s}>
                <Button
                  variant="ghost"
                  size="sm"
                  className="w-full justify-start text-xs text-cx-muted hover:text-interactive"
                  onClick={() => onSuggestionClick?.(s)}
                >
                  {s}
                </Button>
              </li>
            ))}
          </ul>
        </div>
      )}
    </div>
  );
}
