use serde::{Deserialize, Serialize};

use reliq_knowledge::{DocumentId, SnapshotId};
use reliq_knowledge_graph::schema::NodeId;
use reliq_knowledge_graph::traversal::TraversalRequest;
use crate::evidence::AuthorityKind;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvidenceQuery {
    pub objective: String,
    pub targets: Vec<NodeId>,
    pub graph_scope: Vec<String>,
    pub document_scope: Vec<DocumentId>,
    pub authority_filter: Option<AuthorityKind>,
    pub traversal: Option<TraversalRequest>,
    pub snapshot: Option<SnapshotId>,
}
