//! ModernizationAssessmentAgent — readiness score only (no code generation).

use super::schema::ModernizationAssessment;
use crate::agent::{Agent, AgentDiagnostics, AgentManifest, AgentResult};
use reliq_ai::provider::LlmProvider;
use reliq_planner::task::AgentCapability;
use serde_json::Value;
use std::collections::HashMap;

#[derive(Default)]
pub struct ModernizationAssessmentAgent;

#[async_trait::async_trait]
impl Agent for ModernizationAssessmentAgent {
    fn manifest(&self) -> AgentManifest {
        AgentManifest {
            id: "modernization_assessment_agent".to_string(),
            version: "1.0.0".to_string(),
            capability: AgentCapability::Modernization,
            prompt_version: "1.0.0".to_string(),
            schema_version: "1.0.0".to_string(),
        }
    }

    async fn execute(
        &self,
        input: &Value,
        _provider: &dyn LlmProvider,
    ) -> Result<AgentResult, anyhow::Error> {
        // Deterministic readiness heuristic — no codegen, no LLM required.
        let query = input
            .get("query")
            .or_else(|| input.get("code"))
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let loc_hint = input
            .get("line_count")
            .and_then(|v| v.as_u64())
            .unwrap_or(query.lines().count() as u64);

        let mut score: u16 = 70;
        let mut blockers = Vec::new();
        let mut recommendations = Vec::new();
        let mut complexity_drivers = Vec::new();

        let upper = query.to_ascii_uppercase();
        if upper.contains("GOTO ") || upper.contains("ALTER ") {
            score = score.saturating_sub(15);
            blockers.push("Unstructured control flow (GOTO/ALTER)".into());
            complexity_drivers.push("spaghetti_control_flow".into());
        }
        if upper.contains("EXEC CICS") || upper.contains("EXEC SQL") {
            score = score.saturating_sub(10);
            complexity_drivers.push("middleware_coupling".into());
            recommendations.push("Isolate CICS/SQL boundaries behind adapters".into());
        }
        if upper.contains("REDEFINES") {
            score = score.saturating_sub(8);
            complexity_drivers.push("overlapping_data_layouts".into());
        }
        if loc_hint > 2000 {
            score = score.saturating_sub(10);
            complexity_drivers.push("large_program".into());
            recommendations.push("Split large programs before migration".into());
        }
        if blockers.is_empty() {
            recommendations.push("Candidate for incremental strangler migration".into());
        } else {
            recommendations.push("Address blockers before automated modernization".into());
        }
        score = score.min(100);

        let assessment = ModernizationAssessment {
            readiness_score: score,
            blockers: blockers.clone(),
            recommendations: recommendations.clone(),
            complexity_drivers: complexity_drivers.clone(),
            summary: format!(
                "Modernization readiness score {score}/100 (assessment only; no code generated)."
            ),
        };
        let parsed = serde_json::to_value(&assessment)?;
        let mut artifacts = HashMap::new();
        artifacts.insert("modernization_assessment".to_string(), parsed.clone());

        Ok(AgentResult {
            artifacts,
            observations: vec![],
            structured_output: Some(parsed),
            diagnostics: AgentDiagnostics {
                warnings: blockers,
                errors: vec![],
                confidence: Some(8000),
            },
            trace: None,
        })
    }
}
