pub mod adapter;
pub mod confluence;
pub mod git_history;
pub mod jira;
pub mod local_files;

// Re-exports
pub use adapter::{DocumentAdapter, SyncResult};
pub use confluence::{ConfluenceAdapter, ExternalDocsResponse, search_external_docs};
pub use git_history::GitHistoryAdapter;
pub use jira::{ExternalDocHit, JiraAdapter};
pub use local_files::LocalFilesAdapter;
