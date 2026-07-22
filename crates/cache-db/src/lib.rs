#![allow(clippy::too_many_arguments)]
#![allow(unused)]
//! SQLite cache — mirrors `cache_db/sqlite_store.py`.

mod fingerprint;
mod store;

pub use fingerprint::{file_sig, index_fingerprint};
pub use store::{CacheDb, FileAnalysisWrite, InvestigationRecord, ViewerCacheHit};

pub fn db_path(root: &std::path::Path) -> std::path::PathBuf {
    reliq_config::project_data_dir(root).join("cache.db")
}
