export type ChatLinkKind = "program" | "path";

export interface ChatLinkSegment {
  type: "text" | "link";
  value: string;
  linkKind?: ChatLinkKind;
}

const SOURCE_FILE_RE =
  /(?:\\\\\?\\)?(?:[A-Za-z]:)?(?:[/\\][^\s"'`,;:)]+)+\.(?:cbl|cob|cobol|cpy|copy|jcl|proc|prc)(?::\d+)?/gi;

const PROGRAM_RE = /\b[A-Z][A-Z0-9]{1,7}[A-Z0-9]\b/g;

const PROGRAM_STOP_WORDS = new Set([
  "PATH",
  "FILE",
  "RULE",
  "CODE",
  "COPY",
  "USES",
  "FROM",
  "WITH",
  "THIS",
  "THAT",
  "THEY",
  "WHEN",
  "THEN",
  "INTO",
  "OVER",
  "UNDER",
  "ABOUT",
  "SHOULD",
  "CHANGE",
  "PROGRAM",
  "PROGRAMS",
  "BUSINESS",
  "LOGIC",
  "FOLLOWING",
  "CONSIDER",
  "INCREASE",
  "INTEREST",
]);

function isLikelyProgramName(token: string): boolean {
  if (token.length < 4 || token.length > 8) return false;
  if (PROGRAM_STOP_WORDS.has(token)) return false;
  if (!/[A-Z]/.test(token[0])) return false;
  if (!/\d/.test(token)) return false;
  return true;
}

function mergeRanges(
  ranges: { start: number; end: number; kind: ChatLinkKind }[],
): { start: number; end: number; kind: ChatLinkKind }[] {
  const sorted = [...ranges].sort((a, b) => a.start - b.start || b.end - a.end);
  const merged: { start: number; end: number; kind: ChatLinkKind }[] = [];
  for (const range of sorted) {
    const last = merged[merged.length - 1];
    if (!last || range.start >= last.end) {
      merged.push(range);
      continue;
    }
    if (range.end > last.end) {
      last.end = range.end;
    }
  }
  return merged;
}

export function splitChatMessageLinks(content: string): ChatLinkSegment[] {
  if (!content.trim()) return [{ type: "text", value: content }];

  const ranges: { start: number; end: number; kind: ChatLinkKind }[] = [];

  for (const match of content.matchAll(SOURCE_FILE_RE)) {
    if (match.index == null) continue;
    ranges.push({ start: match.index, end: match.index + match[0].length, kind: "path" });
  }

  for (const match of content.matchAll(PROGRAM_RE)) {
    if (match.index == null) continue;
    const token = match[0];
    if (!isLikelyProgramName(token)) continue;
    const overlapsPath = ranges.some((r) => match.index! >= r.start && match.index! < r.end);
    if (overlapsPath) continue;
    ranges.push({ start: match.index, end: match.index + token.length, kind: "program" });
  }

  const merged = mergeRanges(ranges);
  if (!merged.length) return [{ type: "text", value: content }];

  const segments: ChatLinkSegment[] = [];
  let cursor = 0;
  for (const range of merged) {
    if (range.start > cursor) {
      segments.push({ type: "text", value: content.slice(cursor, range.start) });
    }
    segments.push({
      type: "link",
      value: content.slice(range.start, range.end),
      linkKind: range.kind,
    });
    cursor = range.end;
  }
  if (cursor < content.length) {
    segments.push({ type: "text", value: content.slice(cursor) });
  }
  return segments;
}
