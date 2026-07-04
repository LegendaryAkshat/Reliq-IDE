pub mod adapter;
pub mod git_history;
pub mod local_files;

// Re-exports
pub use adapter::{DocumentAdapter, SyncResult};
pub use git_history::GitHistoryAdapter;
pub use local_files::LocalFilesAdapter;
