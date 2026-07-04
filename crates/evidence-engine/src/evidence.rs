use serde::{Deserialize, Serialize};

use crate::ids::EvidenceId;
use reliq_knowledge::{ChunkId, Confidence, DocumentId, Provenance};
use reliq_knowledge_graph::schema::NodeId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EvidenceType {
    Program,
    Paragraph,
    Copybook,
    Jcl,
    Db2Table,
    Requirement,
    Ticket,
    SmeAnnotation,
    Incident,
    GitCommit,
    DocumentChunk,
    BusinessRule,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AuthorityKind {
    EnterprisePolicy,
    Requirement,
    Sme,
    Git,
    Llm,
    Incident,
    Code,
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct AuthorityScore(pub f32);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EvidenceReference {
    Node(NodeId),
    Chunk(ChunkId),
    Document(DocumentId),
    External(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EvidenceLink {
    pub id: EvidenceId,
    pub evidence_type: EvidenceType,
    pub description: String,
    pub confidence: Confidence,
    pub provenance: Provenance,
    pub reference: EvidenceReference,
    pub authority_kind: AuthorityKind,
}
