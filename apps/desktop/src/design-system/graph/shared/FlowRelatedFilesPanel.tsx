import { FileText } from "lucide-react";

interface FlowRelatedFilesPanelProps {
  related?: Record<string, string>;
  onOpenFile: (path: string, name: string) => void;
}

export function FlowRelatedFilesPanel({ related, onOpenFile }: FlowRelatedFilesPanelProps) {
  const entries = Object.entries(related ?? {});
  if (!entries.length) return null;

  return (
    <aside className="flex w-52 shrink-0 flex-col border-r border-overlay bg-surface-card/50">
      <div className="border-b border-overlay px-3 py-2">
        <h3 className="text-[10px] font-semibold uppercase tracking-wider text-cx-muted">Related Files</h3>
      </div>
      <ul className="flex-1 overflow-auto p-2 space-y-0.5">
        {entries.map(([path, name]) => (
          <li key={path}>
            <button
              type="button"
              className="flex w-full items-center gap-2 rounded-lg px-2 py-1.5 text-left text-xs text-cx-text hover:bg-overlay-muted"
              onClick={() => onOpenFile(path, name)}
              title={path}
            >
              <FileText size={12} className="shrink-0 text-cx-muted" />
              <span className="truncate font-mono">{name}</span>
            </button>
          </li>
        ))}
      </ul>
    </aside>
  );
}
