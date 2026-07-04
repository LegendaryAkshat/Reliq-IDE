use thiserror::Error;

#[derive(Debug, Error)]
pub enum KnowledgeError {
    #[error("Failed to parse identifier: {0}")]
    InvalidId(#[from] uuid::Error),

    #[error("Unknown source type: {0}")]
    InvalidSourceType(String),

    #[error("Document chunk validation failed: {0}")]
    ValidationError(String),

    #[error("I/O error during processing: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),

    #[error("General error: {0}")]
    Other(String),
}
