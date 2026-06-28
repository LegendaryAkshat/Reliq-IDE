use thiserror::Error;

/// Errors originating from terminal operations.
#[derive(Debug, Error)]
pub enum TerminalError {
    #[error("terminal operation failed: {0}")]
    OperationFailed(String),
}
