use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::ids::SnapshotId;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KnowledgeSnapshot {
    pub id: SnapshotId,
    pub fingerprint: String,          // Workspace hash or signature
    pub graph_version: String,         // Version/commit of database graph
    pub document_version: String,      // Version/commit of document files
    pub embedding_version: String,     // Model/index version of vector store
    pub rule_version: String,          // AST parser/extraction version
    pub created_at: DateTime<Utc>,
}

impl KnowledgeSnapshot {
    pub fn new(
        fingerprint: String,
        graph_version: String,
        document_version: String,
        embedding_version: String,
        rule_version: String,
    ) -> Self {
        Self {
            id: SnapshotId::new(),
            fingerprint,
            graph_version,
            document_version,
            embedding_version,
            rule_version,
            created_at: Utc::now(),
        }
    }
}
