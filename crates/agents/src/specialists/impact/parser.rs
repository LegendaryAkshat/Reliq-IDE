use super::schema::ImpactAnalysis;
use crate::agent::ScientificObservation;

/// Parses structured impact analysis responses into scientific observations.
pub struct ImpactResponseParser;

impl ImpactResponseParser {
    /// Extracts scientific observations from a parsed `ImpactAnalysis`.
    pub fn extract_observations(analysis: &ImpactAnalysis) -> Vec<ScientificObservation> {
        let mut observations = Vec::new();

        // Observation per artifact group
        let groups: Vec<(&str, &[super::schema::ImpactedArtifact])> = vec![
            ("Programs", &analysis.affected_programs),
            ("Copybooks", &analysis.affected_copybooks),
            ("DB2 Tables", &analysis.affected_db2_tables),
            ("JCL Jobs", &analysis.affected_jobs),
        ];

        for (group_name, artifacts) in groups {
            if artifacts.is_empty() {
                continue;
            }

            let evidence: Vec<String> = artifacts
                .iter()
                .map(|a| {
                    let path_str: Vec<String> = a
                        .propagation_path
                        .iter()
                        .map(|step| format!("{} ({:?})", step.artifact_id, step.artifact_type))
                        .collect();
                    format!(
                        "{} ({:?}, confidence: {} bps, path: {})",
                        a.artifact_id,
                        a.impact_severity,
                        a.confidence_bps,
                        path_str.join(" → ")
                    )
                })
                .collect();

            observations.push(ScientificObservation {
                inference: format!(
                    "{} affected {}: {}",
                    artifacts.len(),
                    group_name.to_lowercase(),
                    artifacts
                        .iter()
                        .map(|a| a.artifact_id.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
                evidence,
                conclusion: format!(
                    "{} {} impacted by change to '{}'",
                    artifacts.len(),
                    group_name.to_lowercase(),
                    analysis.target_id
                ),
            });
        }

        // Summary observation
        observations.push(ScientificObservation {
            inference: format!(
                "Impact analysis for '{}': total radius = {}, overall risk = {} bps",
                analysis.target_id, analysis.total_impact_radius, analysis.overall_risk_bps
            ),
            evidence: vec![],
            conclusion: format!(
                "Change to '{}' affects {} artifacts with {} bps risk",
                analysis.target_id, analysis.total_impact_radius, analysis.overall_risk_bps
            ),
        });

        observations
    }
}
