use thiserror::Error;

#[derive(Debug, Error)]
pub enum DisplayCacheError {
    #[error("database error: {0}")]
    Database(String),
    #[error("io error: {0}")]
    Io(String),
    #[error("snapshot not found: {0}")]
    NotFound(String),
}
