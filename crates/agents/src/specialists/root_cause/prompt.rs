use crate::agent::PromptBuilder;
use reliq_ai::provider::{Message, Role};
use serde_json::Value;

/// Prompt version for the Root Cause Analysis agent.
pub const PROMPT_VERSION: &str = "1.0.0";

/// Builds a multi-section prompt for root cause analysis.
///
/// Follows the `Retriever → Context Builder → Reasoner` separation (Rule 11).
/// The prompt is organized into sections derived from each upstream specialist's
/// artifacts, enabling the LLM to synthesize across multiple evidence sources.
#[derive(Default)]
pub struct RcaPromptBuilder;

#[async_trait::async_trait]
impl PromptBuilder for RcaPromptBuilder {
    async fn build_prompt(&self, context: &Value) -> Result<Vec<Message>, anyhow::Error> {
        let symptom = context
            .get("symptom")
            .and_then(|v| v.as_str())
            .unwrap_or("No symptom description provided.");

        let explain_output =
            serde_json::to_string_pretty(context.get("explain_output").unwrap_or(&Value::Null))?;
        let business_rules =
            serde_json::to_string_pretty(context.get("business_rules").unwrap_or(&Value::Null))?;
        let requirement_traces = serde_json::to_string_pretty(
            context.get("requirement_traces").unwrap_or(&Value::Null),
        )?;
        let dependency_graph =
            serde_json::to_string_pretty(context.get("dependency_graph").unwrap_or(&Value::Null))?;

        let system_prompt = "\
You are a root cause analysis specialist for enterprise COBOL/JCL/PL-I applications. \
Your task is to analyze a reported symptom by synthesizing evidence from multiple upstream \
analysis agents. You must produce ranked hypotheses with supporting and contradicting evidence, \
explicitly eliminate hypotheses that are ruled out, and provide a final conclusion.\n\n\
CRITICAL RULES:\n\
- Never hallucinate evidence. Use ONLY the provided artifacts.\n\
- Rank hypotheses by composite confidence (basis points, 0-10000).\n\
- Provide per-source confidence breakdown for each hypothesis.\n\
- Explicitly state which hypotheses were eliminated and why.\n\
- Reference specific evidence IDs in your reasoning.";

        let user_prompt = format!(
            "## SYMPTOM\n{symptom}\n\n\
             ## PROGRAM UNDERSTANDING (from Explain Agent)\n{explain_output}\n\n\
             ## BUSINESS RULES (from Business Rule Agent)\n{business_rules}\n\n\
             ## REQUIREMENT TRACES (from Trace Agent)\n{requirement_traces}\n\n\
             ## DEPENDENCY STRUCTURE (from Dependency Analysis Agent)\n{dependency_graph}\n\n\
             ## OUTPUT FORMAT\n\
             Produce a JSON object conforming to the RootCauseAnalysis schema with:\n\
             - target_id: the entity under analysis\n\
             - ranked_hypotheses: array of hypotheses with confidence_bps and source_breakdown\n\
             - eliminated_hypotheses: array of ruled-out hypotheses\n\
             - conclusion: synthesis of all evidence\n\
             - overall_confidence_bps: composite confidence"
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
