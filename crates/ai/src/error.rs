use thiserror::Error;

/// Errors originating from AI operations.
#[derive(Debug, Error)]
pub enum AiError {
    #[error("service unavailable: {0}")]
    ServiceUnavailable(String),
    #[error("network failure: {0}")]
    NetworkFailure(String),
    #[error("token limit exceeded")]
    TokenLimitExceeded,
    #[error("schema validation failed: {0}")]
    SchemaValidationFailed(String),
}
