use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::ids::{BundleId, FindingId};
use crate::query::EvidenceQuery;
use crate::ranking::RankedEvidence;
use crate::validator::{Assumption, Conflict, UnansweredQuestion};
use reliq_knowledge::{Confidence, Provenance};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Finding {
    pub id: FindingId,
    pub title: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvidenceBundle {
    pub id: BundleId,
    pub bundle_version: u32,
    pub schema_version: String,
    pub generated_at: DateTime<Utc>,
    pub query: EvidenceQuery,
    pub findings: Vec<Finding>,
    pub evidence: Vec<RankedEvidence>,
    pub conflicts: Vec<Conflict>,
    pub assumptions: Vec<Assumption>,
    pub unanswered_questions: Vec<UnansweredQuestion>,
    pub provenance: Provenance,
    pub confidence: Confidence,
}
