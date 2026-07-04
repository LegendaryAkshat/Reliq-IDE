use super::schema::BusinessRuleExtraction;
use crate::agent::ScientificObservation;

pub struct BusinessRulesResponseParser;

impl BusinessRulesResponseParser {
    pub fn extract_observations(data: &BusinessRuleExtraction) -> Vec<ScientificObservation> {
        data.rules
            .iter()
            .map(|rule| ScientificObservation {
                inference: format!("Rule {}: {}", rule.rule_id, rule.description),
                evidence: data.evidence.clone(),
                conclusion: format!("If {}, then {}", rule.condition, rule.action),
            })
            .collect()
    }
}
