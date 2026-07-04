use serde::{Deserialize, Serialize};

use reliq_knowledge::{Document, DocumentChunk};
use reliq_knowledge_graph::schema::{GraphNode, GraphEdge};
use reliq_evidence_engine::EvidenceBundle;

use crate::manifest::RetrievalManifest;
use crate::metrics::RetrievalMetrics;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetrievalContext {
    pub manifest: RetrievalManifest,
    pub evidence_bundle: EvidenceBundle,
    pub retrieved_nodes: Vec<GraphNode>,
    pub retrieved_edges: Vec<GraphEdge>,
    pub retrieved_chunks: Vec<DocumentChunk>,
    pub retrieved_requirements: Vec<Document>,
    pub retrieved_business_rules: Vec<GraphNode>,
    pub subgraph_nodes: Vec<GraphNode>,
    pub subgraph_edges: Vec<GraphEdge>,
    pub retrieval_metrics: RetrievalMetrics,
}
