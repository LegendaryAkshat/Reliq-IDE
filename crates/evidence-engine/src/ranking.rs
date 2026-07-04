use chrono::Utc;
use serde::{Deserialize, Serialize};

use crate::evidence::{AuthorityKind, EvidenceLink};
use crate::ids::EvidenceId;
use crate::validator::{AuditedEvidence, EvidenceStatus};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RankingPolicy {
    pub authority_weight: f32,
    pub freshness_weight: f32,
    pub graph_weight: f32,
    pub confidence_weight: f32,
    pub validation_weight: f32,
}

impl Default for RankingPolicy {
    fn default() -> Self {
        Self {
            authority_weight: 0.4,
            freshness_weight: 0.2,
            graph_weight: 0.1,
            confidence_weight: 0.2,
            validation_weight: 0.1,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RankingExplanation {
    pub authority_score: f32,
    pub freshness_score: f32,
    pub graph_score: f32,
    pub validation_score: f32,
    pub confidence_score: f32,
    pub final_score: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RankedEvidence {
    pub link: EvidenceLink,
    pub explanation: RankingExplanation,
}

pub struct EvidenceRanker;

impl EvidenceRanker {
    pub fn rank(
        audited_items: Vec<AuditedEvidence>,
        policy: &RankingPolicy,
    ) -> Vec<RankedEvidence> {
        let mut ranked = Vec::new();

        for item in audited_items {
            let candidate = &item.candidate;

            // 1. Authority Score
            let authority_val = match candidate.authority_kind {
                AuthorityKind::EnterprisePolicy => 100.0,
                AuthorityKind::Requirement => 95.0,
                AuthorityKind::Sme => 90.0,
                AuthorityKind::Incident => 85.0,
                AuthorityKind::Code => 80.0, // base source authority
                AuthorityKind::Git => 60.0,
                AuthorityKind::Llm => 20.0,
            };
            let authority_score = authority_val / 100.0;

            // 2. Freshness Score
            let age_seconds = (Utc::now() - candidate.provenance.created_at).num_seconds();
            let age_days = (age_seconds as f32 / 86400.0).max(0.0);
            let freshness_score = (1.0 - (age_days / 365.0)).clamp(0.0, 1.0);

            // 3. Graph Score (placeholder based on description or mock distance)
            let graph_score = if candidate.description.contains("direct") {
                1.0
            } else {
                0.8
            };

            // 4. Validation Score
            let validation_score = match item.status {
                EvidenceStatus::Verified => 1.0,
                EvidenceStatus::Weak => 0.6,
                EvidenceStatus::Conflicting => 0.4,
                EvidenceStatus::Deprecated => 0.3,
                EvidenceStatus::Superseded => 0.2,
                EvidenceStatus::Obsolete => 0.1,
                EvidenceStatus::Missing => 0.0,
            };

            // 5. Confidence Score
            let confidence_score = candidate.confidence.value;

            // 6. Weighted Final Score
            let total_weight = policy.authority_weight
                + policy.freshness_weight
                + policy.graph_weight
                + policy.confidence_weight
                + policy.validation_weight;

            let weighted_sum = (authority_score * policy.authority_weight)
                + (freshness_score * policy.freshness_weight)
                + (graph_score * policy.graph_weight)
                + (validation_score * policy.validation_weight)
                + (confidence_score * policy.confidence_weight);

            let final_score = if total_weight > 0.0 {
                weighted_sum / total_weight
            } else {
                0.0
            };

            let explanation = RankingExplanation {
                authority_score,
                freshness_score,
                graph_score,
                validation_score,
                confidence_score,
                final_score,
            };

            let link = EvidenceLink {
                id: EvidenceId::new(),
                evidence_type: candidate.evidence_type,
                description: candidate.description.clone(),
                confidence: candidate.confidence.clone(),
                provenance: candidate.provenance.clone(),
                reference: candidate.reference.clone(),
                authority_kind: candidate.authority_kind,
            };

            ranked.push(RankedEvidence { link, explanation });
        }

        // Sort by final score descending
        ranked.sort_by(|a, b| {
            b.explanation
                .final_score
                .partial_cmp(&a.explanation.final_score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        ranked
    }
}
