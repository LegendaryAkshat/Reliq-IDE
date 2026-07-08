//! Offline display cache for graph snapshots and API responses.
//!
//! Stores pre-rendered payloads the thin client can browse without a live server.

mod error;
mod store;

pub use error::DisplayCacheError;
pub use store::{DisplayCacheStore, SnapshotMeta};

/// Opens the display cache in the user's app data directory.
pub fn open_default() -> Result<DisplayCacheStore, DisplayCacheError> {
    let dir = reliq_config::reliq_documents_dir();
    std::fs::create_dir_all(&dir).map_err(|e| DisplayCacheError::Io(e.to_string()))?;
    let path = dir.join("display-cache.db");
    DisplayCacheStore::open(&path)
}
