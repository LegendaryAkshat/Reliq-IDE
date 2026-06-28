use thiserror::Error;

/// Errors originating from updater operations.
#[derive(Debug, Error)]
pub enum UpdaterError {
    #[error("update operation failed: {0}")]
    OperationFailed(String),
}
