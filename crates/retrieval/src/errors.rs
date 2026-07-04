use thiserror::Error;

#[derive(Error, Debug)]
pub enum RetrievalError {
    #[error("Retriever error: {0}")]
    Retriever(String),

    #[error("Fusion error: {0}")]
    Fusion(String),

    #[error("Filter error: {0}")]
    Filter(String),

    #[error("Planner error: {0}")]
    Planner(String),

    #[error("Orchestrator error: {0}")]
    Orchestrator(String),

    #[error("Cache error: {0}")]
    Cache(String),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Unknown error: {0}")]
    Unknown(#[from] anyhow::Error),
}
