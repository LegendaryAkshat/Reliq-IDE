use thiserror::Error;

/// Errors originating from core domain operations.
#[derive(Debug, Error)]
pub enum CoreError {
    #[error("invalid configuration: {0}")]
    InvalidConfiguration(String),

    #[error("operation not supported: {0}")]
    NotSupported(String),

    #[error("internal error: {0}")]
    Internal(String),
}
