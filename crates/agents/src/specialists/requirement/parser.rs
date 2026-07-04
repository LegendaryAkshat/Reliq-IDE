use super::schema::RequirementTrace;
use crate::agent::ScientificObservation;

pub struct RequirementResponseParser;

impl RequirementResponseParser {
    pub fn extract_observations(data: &RequirementTrace) -> Vec<ScientificObservation> {
        vec![ScientificObservation {
            inference: format!(
                "Traced requirement {} with {} bps confidence",
                data.requirement_id, data.trace_confidence_bps
            ),
            evidence: data
                .evidence
                .iter()
                .map(|e| e.evidence_id.to_string())
                .collect(),
            conclusion: format!("Requirement traces to {} programs", data.programs.len()),
        }]
    }
}
