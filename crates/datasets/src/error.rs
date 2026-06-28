use thiserror::Error;

/// Errors originating from dataset operations.
#[derive(Debug, Error)]
pub enum DatasetsError {
    #[error("dataset operation failed: {0}")]
    OperationFailed(String),
}
