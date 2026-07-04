use super::schema::ProgramExplanation;
use crate::agent::ScientificObservation;

pub struct ExplainResponseParser;

impl ExplainResponseParser {
    pub fn extract_observations(data: &ProgramExplanation) -> Vec<ScientificObservation> {
        vec![ScientificObservation {
            inference: format!("Program purpose: {}", data.purpose),
            evidence: data
                .inputs
                .iter()
                .chain(data.outputs.iter())
                .cloned()
                .collect(),
            conclusion: data.summary.clone(),
        }]
    }
}
