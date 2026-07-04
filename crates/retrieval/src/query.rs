use reliq_knowledge::{DocumentId, SnapshotId};
use reliq_knowledge_graph::schema::NodeId;
use reliq_knowledge_graph::traversal::TraversalRequest;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RetrievalIntent {
    Explain,
    ImpactAnalysis,
    RootCauseAnalysis,
    RequirementTrace,
    DependencyAnalysis,
    Modernization,
    BusinessRuleDiscovery,
    InvestigationResume,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetrievalQuery {
    pub intent: RetrievalIntent,
    pub objective: String,
    pub targets: Vec<NodeId>,
    pub graph_scope: Vec<String>,
    pub document_scope: Vec<DocumentId>,
    pub max_results: usize,
    pub traversal: Option<TraversalRequest>,
    pub snapshot: Option<SnapshotId>,
}
