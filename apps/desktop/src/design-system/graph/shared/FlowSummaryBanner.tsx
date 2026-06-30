interface FlowSummaryBannerProps {
  summaryHtml?: string | null;
  className?: string;
}

export function FlowSummaryBanner({ summaryHtml, className }: FlowSummaryBannerProps) {
  if (!summaryHtml?.trim()) return null;

  return (
    <div
      className={className ?? "shrink-0 border-b border-overlay bg-surface-card/80 px-4 py-3 text-sm text-cx-text"}
      dangerouslySetInnerHTML={{ __html: summaryHtml }}
    />
  );
}
