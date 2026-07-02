import { renderMarkdown } from "@/lib/markdownPreview";

interface MarkdownPreviewPanelProps {
  content: string;
  fileName?: string;
}

export function MarkdownPreviewPanel({ content, fileName }: MarkdownPreviewPanelProps) {
  const html = renderMarkdown(content);

  return (
    <div className="h-full overflow-auto bg-surface-workspace">
      <div className="mx-auto max-w-3xl px-8 py-8">
        {fileName && (
          <p className="mb-6 text-[10px] font-semibold uppercase tracking-wider text-cx-muted">{fileName}</p>
        )}
        <article
          className="md-preview prose prose-sm max-w-none dark:prose-invert prose-headings:scroll-mt-6 prose-headings:font-semibold prose-a:text-interactive prose-a:no-underline hover:prose-a:underline prose-code:rounded prose-code:bg-overlay-subtle prose-code:px-1.5 prose-code:py-0.5 prose-code:before:content-none prose-code:after:content-none prose-pre:bg-overlay-subtle prose-pre:shadow-none prose-blockquote:border-l-interactive prose-blockquote:text-cx-muted prose-hr:border-overlay prose-table:text-sm"
          dangerouslySetInnerHTML={{ __html: html }}
        />
      </div>
      <style>{`
        .md-preview .md-table-wrap { overflow-x: auto; margin: 1rem 0; }
        .md-preview table { width: 100%; border-collapse: collapse; }
        .md-preview th, .md-preview td { border: 1px solid color-mix(in srgb, var(--cx-border, #3f3f46) 70%, transparent); padding: 0.5rem 0.75rem; text-align: left; vertical-align: top; }
        .md-preview th { background: color-mix(in srgb, var(--cx-overlay, #27272a) 65%, transparent); font-weight: 600; }
        .md-preview tr:nth-child(even) td { background: color-mix(in srgb, var(--cx-overlay, #27272a) 35%, transparent); }
        .md-preview .md-task-list { list-style: none; padding-left: 0; }
        .md-preview .md-task-item { display: flex; align-items: flex-start; gap: 0.5rem; }
        .md-preview .md-task-item input { margin-top: 0.2rem; }
        .md-preview img { max-width: 100%; border-radius: 0.5rem; }
      `}</style>
    </div>
  );
}
