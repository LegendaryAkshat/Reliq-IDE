//! SQLite cache — mirrors `cache_db/sqlite_store.py`.

mod fingerprint;
mod store;

pub use fingerprint::{file_sig, index_fingerprint};
pub use store::{CacheDb, ViewerCacheHit};

pub fn db_path(root: &std::path::Path) -> std::path::PathBuf {
    root.canonicalize()
        .unwrap_or_else(|_| root.to_path_buf())
        .join(".codebase_explorer")
        .join("cache.db")
}
