pub mod adapter;
pub mod local_files;
pub mod git_history;

// Re-exports
pub use adapter::{DocumentAdapter, SyncResult};
pub use local_files::LocalFilesAdapter;
pub use git_history::GitHistoryAdapter;
