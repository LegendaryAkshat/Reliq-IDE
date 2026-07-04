use super::context::BusinessRulesContextBuilder;
use super::parser::BusinessRulesResponseParser;
use super::prompt::BusinessRulesPromptBuilder;
use super::schema::BusinessRuleExtraction;
use crate::agent::{
    Agent, AgentDiagnostics, AgentManifest, AgentResult, ContextBuilder, PromptBuilder,
};
use crate::specialists::base::{JsonResponseParser, SchemaValidator};
use reliq_ai::provider::LlmProvider;
use reliq_planner::task::AgentCapability;
use serde_json::{Value, json};
use std::collections::HashMap;

#[derive(Default)]
pub struct BusinessRuleExtractionAgent {
    context_builder: BusinessRulesContextBuilder,
    prompt_builder: BusinessRulesPromptBuilder,
}

#[async_trait::async_trait]
impl Agent for BusinessRuleExtractionAgent {
    fn manifest(&self) -> AgentManifest {
        AgentManifest {
            id: "business_rule_extraction_agent".to_string(),
            version: "1.0.0".to_string(),
            capability: AgentCapability::BusinessRuleExtraction,
            prompt_version: "1.0.0".to_string(),
            schema_version: "1.0.0".to_string(),
        }
    }

    async fn execute(
        &self,
        input: &Value,
        provider: &dyn LlmProvider,
    ) -> Result<AgentResult, anyhow::Error> {
        let context = self.context_builder.build_context(input).await?;
        let messages = self.prompt_builder.build_prompt(&context).await?;

        let request = reliq_ai::provider::CompletionRequest {
            messages: messages.clone(),
            schema: Some(json!({
                "name": "BusinessRuleExtraction",
                "description": "Extracts business rules from logic"
            })),
            model: "default".to_string(),
            temperature: 0.1,
        };

        let response = provider.chat(request).await?;
        let parsed_json = JsonResponseParser::parse(&response.content)?;
        let structured_data: BusinessRuleExtraction =
            SchemaValidator::validate(parsed_json.clone())?;

        let observations = BusinessRulesResponseParser::extract_observations(&structured_data);

        let mut artifacts = HashMap::new();
        artifacts.insert("business_rules".to_string(), parsed_json.clone());

        let manifest = self.manifest();
        use sha2::{Digest, Sha256};
        let context_bytes = serde_json::to_vec(&context).unwrap_or_default();
        let prompt_bytes = serde_json::to_vec(&messages).unwrap_or_default();

        let mut context_hasher = Sha256::new();
        context_hasher.update(&context_bytes);
        let context_hash = hex::encode(context_hasher.finalize());

        let mut prompt_hasher = Sha256::new();
        prompt_hasher.update(&prompt_bytes);
        let prompt_hash = hex::encode(prompt_hasher.finalize());

        let mut response_hasher = Sha256::new();
        response_hasher.update(response.content.as_bytes());
        let response_hash = hex::encode(response_hasher.finalize());

        let trace = crate::manifest::ExecutionTrace {
            sdk_version: crate::manifest::SDK_VERSION.to_string(),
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

        Ok(AgentResult {
            artifacts,
            observations,
            structured_output: Some(parsed_json),
            diagnostics: AgentDiagnostics {
                warnings: vec![],
                errors: vec![],
                confidence: Some(9500),
            },
            trace: Some(trace),
        })
    }
}
