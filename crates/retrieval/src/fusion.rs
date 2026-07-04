use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::ids::RetrieverId;
use crate::retriever::RetrievalResult;
use reliq_knowledge::{
    AnnotationId, BusinessRuleId, ChunkId, DocumentId, IncidentId, RequirementId, TicketId,
};
use reliq_knowledge_graph::schema::NodeId;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RetrievalArtifact {
    Node(NodeId),
    Document(DocumentId),
    Chunk(ChunkId),
    Requirement(RequirementId),
    BusinessRule(BusinessRuleId),
    Ticket(TicketId),
    Incident(IncidentId),
    Annotation(AnnotationId),
}

impl RetrievalArtifact {
    pub fn to_key(&self) -> String {
        match self {
            Self::Node(id) => format!("node:{}", id.0),
            Self::Document(id) => format!("doc:{}", id.0),
            Self::Chunk(id) => format!("chunk:{}", id.0),
            Self::Requirement(id) => format!("req:{}", id.0),
            Self::BusinessRule(id) => format!("rule:{}", id.0),
            Self::Ticket(id) => format!("ticket:{}", id.0),
            Self::Incident(id) => format!("incident:{}", id.0),
            Self::Annotation(id) => format!("anno:{}", id.0),
        }
    }

    pub fn type_order_value(&self) -> u8 {
        match self {
            Self::Node(_) => 1,
            Self::Document(_) => 2,
            Self::Chunk(_) => 3,
            Self::Requirement(_) => 4,
            Self::BusinessRule(_) => 5,
            Self::Ticket(_) => 6,
            Self::Incident(_) => 7,
            Self::Annotation(_) => 8,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FusedResult {
    pub artifact: RetrievalArtifact,
    pub score: f32,
    pub contributing_retrievers: Vec<RetrieverId>,
}

pub trait FusionStrategy: Send + Sync {
    fn name(&self) -> &str;
    fn fuse(&self, results: &[RetrievalResult]) -> Vec<FusedResult>;
}

pub struct RrfStrategy {
    k: f32,
}

impl RrfStrategy {
    pub fn new(k: f32) -> Self {
        Self { k }
    }
}

impl Default for RrfStrategy {
    fn default() -> Self {
        Self::new(60.0)
    }
}

impl FusionStrategy for RrfStrategy {
    fn name(&self) -> &str {
        "ReciprocalRankFusion"
    }

    fn fuse(&self, results: &[RetrievalResult]) -> Vec<FusedResult> {
        let mut scores: HashMap<String, (RetrievalArtifact, f32, Vec<RetrieverId>)> =
            HashMap::new();

        for result in results {
            let mut artifacts = Vec::new();
            for node in &result.nodes {
                artifacts.push(RetrievalArtifact::Node(node.id.clone()));
            }
            for chunk in &result.chunks {
                artifacts.push(RetrievalArtifact::Chunk(chunk.id));
            }

            for (rank, artifact) in artifacts.into_iter().enumerate() {
                let key = artifact.to_key();
                let rrf_inc = 1.0 / (self.k + (rank as f32 + 1.0));

                let entry = scores
                    .entry(key)
                    .or_insert_with(|| (artifact, 0.0, Vec::new()));
                entry.1 += rrf_inc;
                if !entry.2.contains(&result.retriever) {
                    entry.2.push(result.retriever.clone());
                }
            }
        }

        scores
            .into_values()
            .map(|(artifact, score, contributing_retrievers)| FusedResult {
                artifact,
                score,
                contributing_retrievers,
            })
            .collect()
    }
}

pub struct WeightedFusionStrategy;

impl FusionStrategy for WeightedFusionStrategy {
    fn name(&self) -> &str {
        "WeightedFusion"
    }

    fn fuse(&self, results: &[RetrievalResult]) -> Vec<FusedResult> {
        let mut scores: HashMap<String, (RetrievalArtifact, f32, Vec<RetrieverId>)> =
            HashMap::new();

        for result in results {
            let mut artifacts = Vec::new();
            for node in &result.nodes {
                artifacts.push(RetrievalArtifact::Node(node.id.clone()));
            }
            for chunk in &result.chunks {
                artifacts.push(RetrievalArtifact::Chunk(chunk.id));
            }

            for artifact in artifacts {
                let key = artifact.to_key();
                let entry = scores
                    .entry(key)
                    .or_insert_with(|| (artifact, 0.0, Vec::new()));
                entry.1 += result.score;
                if !entry.2.contains(&result.retriever) {
                    entry.2.push(result.retriever.clone());
                }
            }
        }

        scores
            .into_values()
            .map(|(artifact, score, contributing_retrievers)| FusedResult {
                artifact,
                score,
                contributing_retrievers,
            })
            .collect()
    }
}
