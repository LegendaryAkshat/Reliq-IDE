use super::schema::RootCauseAnalysis;
use crate::agent::ScientificObservation;

/// Parses structured RCA responses into scientific observations.
///
/// Follows the scientific reasoning loop (Rule 12):
/// `Question → Observations → Hypotheses → Evidence → Conclusions`
pub struct RcaResponseParser;

impl RcaResponseParser {
    /// Extracts scientific observations from a parsed `RootCauseAnalysis`.
    pub fn extract_observations(analysis: &RootCauseAnalysis) -> Vec<ScientificObservation> {
        let mut observations = Vec::new();

        // One observation per ranked hypothesis
        for hypothesis in &analysis.ranked_hypotheses {
            let evidence: Vec<String> = hypothesis
                .supporting_evidence
                .iter()
                .map(|e| {
                    format!(
                        "Evidence {} (confidence: {} bps)",
                        e.evidence_id, e.confidence_bps
                    )
                })
                .collect();

            observations.push(ScientificObservation {
                inference: format!(
                    "Hypothesis '{}': {} (composite confidence: {} bps, explain: {} bps, rules: {} bps, trace: {} bps, dependency: {} bps)",
                    hypothesis.hypothesis_id,
                    hypothesis.description,
                    hypothesis.confidence_bps,
                    hypothesis.source_breakdown.explain_bps,
                    hypothesis.source_breakdown.rules_bps,
                    hypothesis.source_breakdown.trace_bps,
                    hypothesis.source_breakdown.dependency_bps,
                ),
                evidence,
                conclusion: format!(
                    "Hypothesis supported by {} evidence items, contradicted by {}",
                    hypothesis.supporting_evidence.len(),
                    hypothesis.contradicting_evidence.len()
                ),
            });
        }

        // One observation per eliminated hypothesis
        for eliminated in &analysis.eliminated_hypotheses {
            observations.push(ScientificObservation {
                inference: format!(
                    "ELIMINATED '{}': {}",
                    eliminated.hypothesis_id, eliminated.description
                ),
                evidence: eliminated
                    .contradicting_evidence
                    .iter()
                    .map(|e| format!("Contradicting: {}", e.evidence_id))
                    .collect(),
                conclusion: format!("Eliminated: {}", eliminated.elimination_reason),
            });
        }

        // Final conclusion observation
        observations.push(ScientificObservation {
            inference: format!(
                "RCA conclusion for '{}' (overall confidence: {} bps)",
                analysis.target_id, analysis.overall_confidence_bps
            ),
            evidence: vec![],
            conclusion: analysis.conclusion.clone(),
        });

        observations
    }
}
