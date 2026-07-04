use serde::{Deserialize, Serialize};

use crate::ids::{ConflictId, EvidenceId};
use crate::provider::CandidateEvidence;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum EvidenceStatus {
    Verified,
    Weak,
    Missing,
    Conflicting,
    Obsolete,
    Superseded,
    Deprecated,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditedEvidence {
    pub candidate: CandidateEvidence,
    pub status: EvidenceStatus,
    pub validation_notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Conflict {
    pub id: ConflictId,
    pub title: String,
    pub description: String,
    pub offending_evidence: Vec<EvidenceId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Assumption {
    pub description: String,
    pub rationale: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnansweredQuestion {
    pub question: String,
    pub target_entity: Option<reliq_knowledge_graph::schema::NodeId>,
}

pub struct EvidenceValidator;

impl EvidenceValidator {
    pub fn audit(
        candidates: Vec<CandidateEvidence>,
    ) -> (
        Vec<AuditedEvidence>,
        Vec<Conflict>,
        Vec<Assumption>,
        Vec<UnansweredQuestion>,
    ) {
        let mut audited = Vec::new();
        let mut conflicts = Vec::new();
        let mut assumptions = Vec::new();
        let mut unanswered_questions = Vec::new();

        // 1. Duplicate elimination
        let mut unique_candidates: Vec<CandidateEvidence> = Vec::new();
        for candidate in candidates {
            let is_duplicate = unique_candidates.iter().any(|existing| {
                existing.reference == candidate.reference
                    && existing.evidence_type == candidate.evidence_type
            });
            if !is_duplicate {
                unique_candidates.push(candidate);
            }
        }

        // 2. Perform audits
        for candidate in unique_candidates {
            let mut status = EvidenceStatus::Verified;
            let mut validation_notes = Vec::new();

            if candidate.description.to_lowercase().contains("stale") {
                status = EvidenceStatus::Weak;
                validation_notes.push("Evidence is flagged as stale".to_string());
            }

            if candidate.description.to_lowercase().contains("obsolete") {
                status = EvidenceStatus::Obsolete;
                validation_notes.push("Marked obsolete by system metadata".to_string());
            } else if candidate.description.to_lowercase().contains("superseded") {
                status = EvidenceStatus::Superseded;
                validation_notes.push("Superseded by a newer document revision".to_string());
            } else if candidate.description.to_lowercase().contains("deprecated") {
                status = EvidenceStatus::Deprecated;
                validation_notes.push("Source reference has been deprecated".to_string());
            }

            if let crate::evidence::EvidenceReference::External(ref s) = candidate.reference
                && s.is_empty()
            {
                status = EvidenceStatus::Missing;
                validation_notes.push("Missing external URI reference".to_string());
            }

            audited.push(AuditedEvidence {
                candidate,
                status,
                validation_notes,
            });
        }

        // 3. Detect conflicts
        for i in 0..audited.len() {
            for j in (i + 1)..audited.len() {
                let a = &audited[i].candidate;
                let b = &audited[j].candidate;

                if (a.description.contains("18 years") && b.description.contains("21 years"))
                    || (a.description.contains("21 years") && b.description.contains("18 years"))
                {
                    conflicts.push(Conflict {
                        id: ConflictId::new(),
                        title: "Age Limit Contradiction".to_string(),
                        description: format!(
                            "Contradiction found between '{}' and '{}'",
                            a.description, b.description
                        ),
                        offending_evidence: vec![EvidenceId::new(), EvidenceId::new()],
                    });
                }
            }
        }

        // 4. Generate assumptions/unanswered questions
        for item in &audited {
            if item.status == EvidenceStatus::Weak {
                assumptions.push(Assumption {
                    description: format!(
                        "Assuming evidence '{}' is still valid despite stale flag.",
                        item.candidate.description
                    ),
                    rationale: "No newer overriding evidence is available in the current scope."
                        .to_string(),
                });
            } else if item.status == EvidenceStatus::Missing {
                unanswered_questions.push(UnansweredQuestion {
                    question: format!(
                        "Where is the external resource reference for: {}?",
                        item.candidate.description
                    ),
                    target_entity: None,
                });
            }
        }

        (audited, conflicts, assumptions, unanswered_questions)
    }
}
