//! Pluggable intelligence components: canonicalization, deduplication, embedding.

pub mod canonicalization;
pub mod deduplication;
pub mod embedding;

pub use canonicalization::{DefaultAliasResolver, DefaultCanonicalizer, DefaultNormalizer};
pub use deduplication::DefaultDeduplicator;
pub use embedding::{DEFAULT_EMBEDDING_DIM, HashEmbeddingProvider};
