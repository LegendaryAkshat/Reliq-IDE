export interface RagModes {
  graph?: boolean;
  vector_lexical?: boolean;
  vector_semantic?: boolean;
  llm_chat?: boolean;
}

export interface RagStatus {
  vector_index_built: boolean;
  lexical_index_built?: boolean;
  semantic_index_built?: boolean;
  building: boolean;
  embeddings_available: boolean;
  graph_ready: boolean;
}

export function ragModeLabel(
  health?: { ai_configured?: boolean; embeddings_available?: boolean; rag_modes?: RagModes },
  ragStatus?: RagStatus | null,
): string {
  if (health?.ai_configured && ragStatus?.semantic_index_built) {
    return "AI chat + semantic RAG";
  }
  if (ragStatus?.building) {
    return "Building vector index…";
  }
  if (ragStatus?.lexical_index_built || ragStatus?.vector_index_built) {
    return ragStatus?.semantic_index_built
      ? "Hybrid RAG (graph + semantic vectors)"
      : "Hybrid RAG (graph + lexical)";
  }
  if (health?.rag_modes?.vector_lexical) {
    return "Graph RAG — indexing…";
  }
  return "Graph RAG — no API key";
}
