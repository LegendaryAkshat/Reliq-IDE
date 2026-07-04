use crate::error::AiError;
use crate::provider::{
    CompletionRequest, CompletionResponse, LlmProvider, ProviderCapabilities, TokenUsage,
};

#[derive(Default)]
pub struct MockProvider;

#[async_trait::async_trait]
impl LlmProvider for MockProvider {
    fn capabilities(&self) -> ProviderCapabilities {
        ProviderCapabilities {
            chat: true,
            structured_output: true,
            streaming: false,
            tool_calls: false,
            image_generation: false,
            max_context_tokens: 8192,
            max_output_tokens: 4096,
        }
    }

    async fn chat(&self, _request: CompletionRequest) -> Result<CompletionResponse, AiError> {
        Ok(CompletionResponse {
            content: "Mock response".to_string(),
            usage: TokenUsage {
                prompt_tokens: 10,
                completion_tokens: 2,
                total_tokens: 12,
            },
            model: "mock-model".to_string(),
            finish_reason: Some("stop".to_string()),
            request_id: Some("mock-id-123".to_string()),
            latency_ms: 10,
        })
    }

    async fn structured(&self, _request: CompletionRequest) -> Result<CompletionResponse, AiError> {
        Ok(CompletionResponse {
            content: r#"{"status": "success"}"#.to_string(),
            usage: TokenUsage {
                prompt_tokens: 10,
                completion_tokens: 5,
                total_tokens: 15,
            },
            model: "mock-model".to_string(),
            finish_reason: Some("stop".to_string()),
            request_id: Some("mock-id-124".to_string()),
            latency_ms: 10,
        })
    }
}
