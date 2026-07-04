use serde_json::{Value, json};
use std::sync::Arc;

use crate::agent::{
    Agent, AgentDiagnostics, AgentManifest, AgentResult, ContextBuilder, PromptBuilder,
};
use crate::manifest::{ExecutionTrace, SDK_VERSION};
use reliq_ai::provider::{CompletionRequest, LlmProvider};
use reliq_planner::task::AgentCapability;

use super::context::ImpactContextBuilder;
use super::parser::ImpactResponseParser;
use super::prompt::ImpactPromptBuilder;
use super::schema::ImpactAnalysis;

/// Impact Analysis specialist agent.
///
/// Per ADR-0039, this synthesis agent consumes only immutable execution
/// artifacts from upstream stages (primarily DependencyAnalysis, optionally
/// Trace and BusinessRuleExtraction).
///
/// Produces a structured blast radius assessment with propagation chains.
pub struct ImpactAnalysisAgent {
    context_builder: Arc<dyn ContextBuilder>,
    prompt_builder: Arc<dyn PromptBuilder>,
}

impl Default for ImpactAnalysisAgent {
    fn default() -> Self {
        Self {
            context_builder: Arc::new(ImpactContextBuilder),
            prompt_builder: Arc::new(ImpactPromptBuilder),
        }
    }
}

#[async_trait::async_trait]
impl Agent for ImpactAnalysisAgent {
    fn manifest(&self) -> AgentManifest {
        AgentManifest {
            id: "reliq_impact_analysis".to_string(),
            version: "1.0.0".to_string(),
            capability: AgentCapability::Impact,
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

        // 1. Build context (validates required upstream artifacts)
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
            "name": "ImpactAnalysis",
            "description": "Impact analysis with propagation chains and risk assessment"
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
        let parsed: ImpactAnalysis = serde_json::from_str(&response.content)?;
        let observations = ImpactResponseParser::extract_observations(&parsed);

        let mut artifacts = std::collections::HashMap::new();
        artifacts.insert(
            "impact_analysis".to_string(),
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
