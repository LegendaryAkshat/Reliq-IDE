export function domainAnswerHeader(query: string, ragMode?: string): string {
  if (ragMode === "impact") {
    return "Impact analysis:";
  }
  const topic = query.trim().replace(/\?$/, "");
  const modeLabel =
    ragMode === "hybrid"
      ? "hybrid graph + vector search"
      : ragMode === "graph"
        ? "graph search"
        : ragMode
          ? `${ragMode} search`
          : "graph search";
  return `Programs related to "${topic}" (${modeLabel}):`;
}
