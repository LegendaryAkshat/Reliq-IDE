use reliq_evidence_engine::ids::EvidenceId;
use reliq_retrieval::fusion::RetrievalArtifact;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvidenceReference {
    pub evidence_id: EvidenceId,
    pub artifact: RetrievalArtifact,
    pub confidence_bps: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequirementTrace {
    pub requirement_id: String,
    pub programs: Vec<String>,
    pub paragraphs: Vec<String>,
    pub copybooks: Vec<String>,
    pub business_rules: Vec<String>,
    pub evidence: Vec<EvidenceReference>,
    pub trace_confidence_bps: u16,
}
