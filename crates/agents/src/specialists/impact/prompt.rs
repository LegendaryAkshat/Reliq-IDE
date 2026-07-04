use crate::agent::PromptBuilder;
use reliq_ai::provider::{Message, Role};
use serde_json::Value;

/// Prompt version for the Impact Analysis agent.
pub const PROMPT_VERSION: &str = "1.0.0";

/// Builds a multi-section prompt for impact analysis.
///
/// Analyzes blast radius through dependency chains, enriched with
/// requirement traces and business rules when available.
#[derive(Default)]
pub struct ImpactPromptBuilder;

#[async_trait::async_trait]
impl PromptBuilder for ImpactPromptBuilder {
    async fn build_prompt(&self, context: &Value) -> Result<Vec<Message>, anyhow::Error> {
        let target_change = context
            .get("target_change")
            .and_then(|v| v.as_str())
            .unwrap_or("No change description provided.");

        let dependency_graph =
            serde_json::to_string_pretty(context.get("dependency_graph").unwrap_or(&Value::Null))?;

        let mut optional_sections = String::new();

        if let Some(traces) = context.get("requirement_traces") {
            let traces_str = serde_json::to_string_pretty(traces)?;
            optional_sections.push_str(&format!("\n## REQUIREMENT TRACES\n{traces_str}\n"));
        }

        if let Some(rules) = context.get("business_rules") {
            let rules_str = serde_json::to_string_pretty(rules)?;
            optional_sections.push_str(&format!("\n## BUSINESS RULES\n{rules_str}\n"));
        }

        let system_prompt = "\
You are an impact analysis specialist for enterprise COBOL/JCL/PL-I applications. \
Your task is to determine the blast radius of a proposed change by analyzing dependency \
chains and identifying all affected artifacts. You must model impact propagation as \
explicit chains showing how changes flow through the system.\n\n\
CRITICAL RULES:\n\
- Never invent dependencies that are not in the provided dependency graph.\n\
- Classify impact severity (Critical, High, Medium, Low, Informational).\n\
- Model propagation as structured chains with artifact types and reasons.\n\
- Report confidence in basis points (0-10000) for each affected artifact.\n\
- Group affected artifacts by type (programs, copybooks, DB2 tables, jobs).";

        let user_prompt = format!(
            "## PROPOSED CHANGE\n{target_change}\n\n\
             ## DEPENDENCY STRUCTURE\n{dependency_graph}\n\
             {optional_sections}\n\
             ## OUTPUT FORMAT\n\
             Produce a JSON object conforming to the ImpactAnalysis schema with:\n\
             - target_id: the entity being changed\n\
             - affected_programs, affected_copybooks, affected_db2_tables, affected_jobs\n\
             - Each affected artifact must include propagation_path as Vec<PropagationStep>\n\
             - total_impact_radius: total number of affected artifacts\n\
             - overall_risk_bps: composite risk assessment"
        );

        Ok(vec![
            Message {
                role: Role::System,
                content: system_prompt.to_string(),
            },
            Message {
                role: Role::User,
                content: user_prompt,
            },
        ])
    }
}
