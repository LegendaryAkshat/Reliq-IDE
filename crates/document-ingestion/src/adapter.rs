use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncResult {
    pub processed_count: usize,
    pub created_count: usize,
    pub updated_count: usize,
    pub errors: Vec<String>,
}

impl SyncResult {
    pub fn new() -> Self {
        Self {
            processed_count: 0,
            created_count: 0,
            updated_count: 0,
            errors: Vec::new(),
        }
    }
}

impl Default for SyncResult {
    fn default() -> Self {
        Self::new()
    }
}

/// The DocumentAdapter trait represents the ingestion interface.
/// Since RELIQ uses Rust 2024, async fn is natively supported within traits.
#[allow(async_fn_in_trait)]
pub trait DocumentAdapter: Send + Sync {
    /// Return the human-readable identifier of the adapter
    fn name(&self) -> &str;

    /// Establish connection and authenticate with target system
    async fn authenticate(&self) -> anyhow::Result<()>;

    /// Discover unique resource IDs or file paths from the source
    async fn discover_documents(&self) -> anyhow::Result<Vec<String>>;

    /// Fetch and build a full Document object by its source ID
    async fn fetch_document(&self, id: &str) -> anyhow::Result<reliq_knowledge::Document>;

    /// Synchronize all available documents from the source
    async fn sync(&self) -> anyhow::Result<SyncResult>;
}
