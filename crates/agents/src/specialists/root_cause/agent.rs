use serde_json::{Value, json};
use std::sync::Arc;

use crate::agent::{
    Agent, AgentDiagnostics, AgentManifest, AgentResult, ContextBuilder, PromptBuilder,
};
use crate::manifest::{ExecutionTrace, SDK_VERSION};
use reliq_ai::provider::{CompletionRequest, LlmProvider};
use reliq_planner::task::AgentCapability;

use super::context::RcaContextBuilder;
use super::parser::RcaResponseParser;
use super::prompt::RcaPromptBuilder;
use super::schema::RootCauseAnalysis;

/// Root Cause Analysis specialist agent.
///
/// This is the first **synthesis agent** in RELIQ. Per ADR-0039, it consumes
/// only immutable execution artifacts from upstream stages and never references
/// concrete specialist implementations.
///
/// Upstream dependencies (must be scheduled before this in the DAG):
/// - `Explain`
/// - `BusinessRuleExtraction`
/// - `Trace`
/// - `DependencyAnalysis`
pub struct RootCauseAnalysisAgent {
    context_builder: Arc<dyn ContextBuilder>,
    prompt_builder: Arc<dyn PromptBuilder>,
}

impl Default for RootCauseAnalysisAgent {
    fn default() -> Self {
        Self {
            context_builder: Arc::new(RcaContextBuilder),
            prompt_builder: Arc::new(RcaPromptBuilder),
        }
    }
}

#[async_trait::async_trait]
impl Agent for RootCauseAnalysisAgent {
    fn manifest(&self) -> AgentManifest {
        AgentManifest {
            id: "reliq_root_cause_analysis".to_string(),
            version: "1.0.0".to_string(),
            capability: AgentCapability::RootCause,
            prompt_version: super::prompt::PROMPT_VERSION.to_string(),
            schema_version: "1.0.0".to_string(),
        }
    }

    async fn execute(
        &self,
        input: &Value,
        provider: &dyn LlmProvider,
    ) -> Result<AgentResult, anyhow::Error> {
        let manifest = self.manifest();

        // 1. Build context (validates upstream artifacts + schema versions)
        let context = self.context_builder.build_context(input).await?;
        let context_str = serde_json::to_string(&context).unwrap_or_default();
        use sha2::{Digest, Sha256};
        let mut hasher = Sha256::new();
        hasher.update(context_str.as_bytes());
        let context_hash = hex::encode(hasher.finalize());

        // 2. Build prompt
        let messages = self.prompt_builder.build_prompt(&context).await?;
        let mut hasher = Sha256::new();
        let messages_str = serde_json::to_string(&messages).unwrap_or_default();
        hasher.update(messages_str.as_bytes());
        let prompt_hash = hex::encode(hasher.finalize());

        // 3. Call provider
        let schema = json!({
            "name": "RootCauseAnalysis",
            "description": "Root cause analysis with ranked hypotheses, eliminated hypotheses, and conclusion"
        });

        let request = CompletionRequest {
            messages,
            schema: Some(schema),
            model: "default".to_string(),
            temperature: 0.1,
        };

        let response = provider.structured(request).await?;

        // 4. Hash response
        let mut hasher = Sha256::new();
        hasher.update(response.content.as_bytes());
        let response_hash = hex::encode(hasher.finalize());

        // 5. Record execution trace
        let trace = ExecutionTrace {
            sdk_version: SDK_VERSION.to_string(),
            provider: "mock".to_string(),
            model: response.model.clone(),
            temperature: 0.1,
            token_usage: response.usage.total_tokens,
            latency_ms: response.latency_ms,
            retries: 0,
            cache_hits: 0,
            agent_version: manifest.version,
            schema_version: manifest.schema_version,
            prompt_version: manifest.prompt_version,
            context_hash,
            prompt_hash,
            response_hash,
        };

        // 6. Parse and validate structured output
        let parsed: RootCauseAnalysis = serde_json::from_str(&response.content)?;
        let observations = RcaResponseParser::extract_observations(&parsed);

        let mut artifacts = std::collections::HashMap::new();
        artifacts.insert(
            "root_cause_analysis".to_string(),
            serde_json::to_value(parsed.clone())?,
        );

        Ok(AgentResult {
            artifacts,
            observations,
            structured_output: Some(serde_json::to_value(parsed)?),
            diagnostics: AgentDiagnostics::default(),
            trace: Some(trace),
        })
    }
}
