import { splitChatMessageLinks } from "@/lib/chatMessageLinks";
import { cn } from "@/lib/utils";

interface ChatMessageContentProps {
  content: string;
  className?: string;
  onProgramClick?: (program: string) => void;
  onPathClick?: (path: string) => void;
}

export function ChatMessageContent({
  content,
  className,
  onProgramClick,
  onPathClick,
}: ChatMessageContentProps) {
  const segments = splitChatMessageLinks(content);

  return (
    <span className={cn("whitespace-pre-wrap", className)}>
      {segments.map((segment, index) => {
        if (segment.type === "text") {
          return <span key={index}>{segment.value}</span>;
        }
        if (segment.linkKind === "path") {
          return (
            <button
              key={index}
              type="button"
              onClick={() => onPathClick?.(segment.value)}
              className="mx-0.5 inline rounded-md border border-interactive/20 bg-interactive/5 px-1.5 py-0.5 font-mono text-[11px] text-interactive hover:bg-interactive/10 hover:underline"
            >
              {segment.value}
            </button>
          );
        }
        return (
          <button
            key={index}
            type="button"
            onClick={() => onProgramClick?.(segment.value)}
            className="mx-0.5 inline font-mono font-semibold text-interactive hover:underline"
          >
            {segment.value}
          </button>
        );
      })}
    </span>
  );
}
