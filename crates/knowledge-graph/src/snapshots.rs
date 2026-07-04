use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::schema::{GraphEdge, GraphNode, NodeId};
use reliq_knowledge::{Document, DocumentChunk};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphSnapshot {
    pub id: String,
    pub fingerprint: String,
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentSnapshot {
    pub id: String,
    pub documents: Vec<Document>,
    pub chunks: Vec<DocumentChunk>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvestigationSnapshot {
    pub id: String,
    pub title: String,
    pub summary: String,
    pub associated_nodes: Vec<NodeId>,
    pub created_at: DateTime<Utc>,
}

impl GraphSnapshot {
    pub fn new(fingerprint: String, nodes: Vec<GraphNode>, edges: Vec<GraphEdge>) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            fingerprint,
            nodes,
            edges,
            created_at: Utc::now(),
        }
    }
}

impl DocumentSnapshot {
    pub fn new(documents: Vec<Document>, chunks: Vec<DocumentChunk>) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            documents,
            chunks,
            created_at: Utc::now(),
        }
    }
}

impl InvestigationSnapshot {
    pub fn new(title: String, summary: String, associated_nodes: Vec<NodeId>) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            title,
            summary,
            associated_nodes,
            created_at: Utc::now(),
        }
    }
}
