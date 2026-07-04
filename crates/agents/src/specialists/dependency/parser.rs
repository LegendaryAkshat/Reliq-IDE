use super::schema::DependencyAnalysis;
use crate::agent::ScientificObservation;

pub struct DependencyResponseParser;

impl DependencyResponseParser {
    pub fn extract_observations(data: &DependencyAnalysis) -> Vec<ScientificObservation> {
        vec![ScientificObservation {
            inference: format!(
                "Analyzed {} dependencies for target {}",
                data.dependencies.len(),
                data.target_id
            ),
            evidence: data
                .dependencies
                .iter()
                .map(|d| format!("{} -> {}", d.source, d.target))
                .collect(),
            conclusion: format!(
                "Dependency analysis completed with {} bps confidence",
                data.trace_confidence_bps
            ),
        }]
    }
}
