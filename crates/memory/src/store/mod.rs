//! Storage backends for the memory layer.
//!
//! SQLite is the first concrete backend. Additional backends implement the same
//! repository, [`MemoryStore`](crate::traits::MemoryStore), and
//! [`MigrationRunner`](crate::traits::MigrationRunner) traits and are validated
//! against the shared repository contract test suite.

pub mod sqlite;

pub use sqlite::SqliteMemoryStore;
