use thiserror::Error;

/// Errors originating from workspace operations.
#[derive(Debug, Error)]
pub enum WorkspaceError {
    #[error("workspace operation failed: {0}")]
    OperationFailed(String),
}
