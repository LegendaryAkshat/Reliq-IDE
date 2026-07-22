//! Settings-backed LLM provider for agent execution (falls back to mock when unconfigured).

use crate::error::AiError;
use crate::provider::{
    CompletionRequest, CompletionResponse, LlmProvider, ProviderCapabilities, Role, TokenUsage,
};
use crate::providers::complete_chat;
use crate::settings::{is_chat_configured, load_ai_settings};

/// Uses the same AI settings as chat (`load_ai_settings` / `complete_chat`).
pub struct SettingsLlmProvider;

#[async_trait::async_trait]
impl LlmProvider for SettingsLlmProvider {
    fn capabilities(&self) -> ProviderCapabilities {
        ProviderCapabilities {
            chat: true,
            structured_output: true,
            streaming: false,
            tool_calls: false,
            image_generation: false,
            max_context_tokens: 128_000,
            max_output_tokens: 8192,
        }
    }

    async fn chat(&self, request: CompletionRequest) -> Result<CompletionResponse, AiError> {
        let settings = load_ai_settings();
        let model = if request.model == "default" || request.model.is_empty() {
            settings.chat_model.clone()
        } else {
            request.model.clone()
        };
        let messages: Vec<serde_json::Value> = request
            .messages
            .iter()
            .map(|m| {
                let role = match m.role {
                    Role::System => "system",
                    Role::User => "user",
                    Role::Assistant => "assistant",
                };
                serde_json::json!({ "role": role, "content": m.content })
            })
            .collect();
        let started = std::time::Instant::now();
        let content = complete_chat(&messages).map_err(AiError::NetworkFailure)?;
        Ok(CompletionResponse {
            content,
            usage: TokenUsage::default(),
            model,
            finish_reason: Some("stop".into()),
            request_id: None,
            latency_ms: started.elapsed().as_millis() as u64,
        })
    }

    async fn structured(&self, request: CompletionRequest) -> Result<CompletionResponse, AiError> {
        self.chat(request).await
    }
}

/// Prefer configured settings provider; otherwise MockProvider.
pub fn agent_llm_provider() -> std::sync::Arc<dyn LlmProvider> {
    if is_chat_configured() {
        std::sync::Arc::new(SettingsLlmProvider)
    } else {
        std::sync::Arc::new(crate::mock::MockProvider)
    }
}
