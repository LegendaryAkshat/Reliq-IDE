use thiserror::Error;

/// Errors originating from job operations.
#[derive(Debug, Error)]
pub enum JobsError {
    #[error("job operation failed: {0}")]
    OperationFailed(String),
}
