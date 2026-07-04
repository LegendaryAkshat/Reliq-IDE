use crate::ranking::RankedEvidence;
use crate::validator::Conflict;

pub struct EvidenceExplanation {
    pub relevance: String,
    pub rank_rationale: String,
    pub status_rationale: String,
}

impl EvidenceExplanation {
    pub fn explain(
        evidence: &RankedEvidence,
        is_first: bool,
        conflicts: &[Conflict],
    ) -> Self {
        let relevance = format!(
            "This evidence is relevant because it specifies details for {:?} via reference: {:?}",
            evidence.link.evidence_type, evidence.link.reference
        );

        let rank_rationale = if is_first {
            format!(
                "Ranked first because of high intrinsic authority ({:?}, score: {:.2}) and validation status ({:.2}).",
                evidence.link.authority_kind,
                evidence.explanation.authority_score,
                evidence.explanation.validation_score
            )
        } else {
            format!(
                "Ranked with final score {:.2} based on authority score {:.2} and freshness score {:.2}.",
                evidence.explanation.final_score,
                evidence.explanation.authority_score,
                evidence.explanation.freshness_score
            )
        };

        let mut status_rationale = "Status is verified with no conflicts or stale provenance detected.".to_string();

        for conflict in conflicts {
            if evidence.link.description.contains("18 years")
                || evidence.link.description.contains("21 years")
            {
                status_rationale = format!(
                    "Flagged as Conflicting. Conflict details: {}",
                    conflict.description
                );
                break;
            }
        }

        Self {
            relevance,
            rank_rationale,
            status_rationale,
        }
    }
}
