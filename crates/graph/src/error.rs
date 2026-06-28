use thiserror::Error;

/// Errors originating from graph operations.
#[derive(Debug, Error)]
pub enum GraphError {
    #[error("graph operation failed: {0}")]
    OperationFailed(String),
}
