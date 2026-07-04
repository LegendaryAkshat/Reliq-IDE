use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RetrievalStage {
    Planning,
    Retrieval,
    Fusion,
    Filtering,
    Ranking,
    ContextBuilding,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StageTiming {
    pub stage: RetrievalStage,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RetrievalMetrics {
    pub nodes_visited: usize,
    pub edges_traversed: usize,
    pub documents_searched: usize,
    pub chunks_retrieved: usize,
    pub graph_depth: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OrchestrationMetrics {
    pub stages: Vec<StageTiming>,
    pub cache_lookup_count: u64,
    pub parallel_tasks: usize,
    pub total_latency_ms: u64,
}
