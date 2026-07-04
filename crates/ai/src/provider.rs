use serde::{Deserialize, Serialize};

/// The role of a message sender.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    /// System prompt.
    System,
    /// User message.
    User,
    /// Assistant (AI) message.
    Assistant,
}

/// A single message in a conversation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    /// The role of the sender.
    pub role: Role,
    /// The content of the message.
    pub content: String,
}

/// A generic request to an LLM provider.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompletionRequest {
    /// The conversation history.
    pub messages: Vec<Message>,
    /// Optional structured schema.
    pub schema: Option<serde_json::Value>,
    /// The model to use.
    pub model: String,
    /// The sampling temperature.
    pub temperature: f32,
}

/// Token usage metrics for a completion request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TokenUsage {
    pub prompt_tokens: usize,
    pub completion_tokens: usize,
    pub total_tokens: usize,
}

/// A generic response from an LLM provider.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompletionResponse {
    /// The raw string content of the response.
    pub content: String,
    /// Token usage metrics.
    pub usage: TokenUsage,
    /// The model that generated this response.
    pub model: String,
    /// The reason the completion finished (e.g., "stop", "length").
    pub finish_reason: Option<String>,
    /// An optional provider-specific request identifier.
    pub request_id: Option<String>,
    /// The latency of the request in milliseconds.
    pub latency_ms: u64,
}

/// Explicit capabilities advertised by an LLM provider.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProviderCapabilities {
    pub chat: bool,
    pub structured_output: bool,
    pub streaming: bool,
    pub tool_calls: bool,
    pub image_generation: bool,
    pub max_context_tokens: usize,
    pub max_output_tokens: usize,
}

/// A generic capability-based trait for AI providers.
///
/// **Invariant**: The LLM Provider is strictly isolated from the orchestrator logic.
/// It takes plain text/JSON and returns plain text/JSON.
#[async_trait::async_trait]
pub trait LlmProvider: Send + Sync {
    /// Advertises the capabilities of this provider.
    fn capabilities(&self) -> ProviderCapabilities;

    /// Performs a standard chat completion.
    async fn chat(
        &self,
        request: CompletionRequest,
    ) -> Result<CompletionResponse, crate::error::AiError>;

    /// Performs a structured completion ensuring the output matches the provided schema.
    async fn structured(
        &self,
        request: CompletionRequest,
    ) -> Result<CompletionResponse, crate::error::AiError>;
}
