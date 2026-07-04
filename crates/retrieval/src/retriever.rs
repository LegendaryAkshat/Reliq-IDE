use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::ids::RetrieverId;
use crate::query::RetrievalQuery;
use reliq_knowledge::DocumentChunk;
use reliq_knowledge_graph::schema::{GraphEdge, GraphNode};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RetrievalCapability {
    Graph,
    Keyword,
    Requirements,
    BusinessRules,
    Git,
    Tickets,
    Sme,
    Incident,
    Vector,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetrievalResult {
    pub retriever: RetrieverId,
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
    pub chunks: Vec<DocumentChunk>,
    pub score: f32,
}

#[async_trait]
pub trait Retriever: Send + Sync {
    fn name(&self) -> &str;
    fn capability(&self) -> RetrievalCapability;
    async fn retrieve(&self, query: &RetrievalQuery) -> anyhow::Result<Vec<RetrievalResult>>;
}
