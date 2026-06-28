use thiserror::Error;

/// Errors related to logging initialization.
#[derive(Debug, Error)]
pub enum LoggingError {
    #[error("failed to initialize logging subscriber: {0}")]
    InitializationFailed(String),
}
