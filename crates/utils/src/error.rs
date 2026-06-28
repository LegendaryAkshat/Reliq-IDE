use thiserror::Error;

/// Errors originating from utility operations.
#[derive(Debug, Error)]
pub enum UtilsError {
    #[error("identifier generation failed: {0}")]
    IdentifierGeneration(String),
}
