use thiserror::Error;

/// Errors originating from AI operations.
#[derive(Debug, Error)]
pub enum AiError {
    #[error("service unavailable: {0}")]
    ServiceUnavailable(String),
}
