pub mod chunker;
pub mod metadata;
pub mod normalizer;

// Re-exports
pub use chunker::chunk_document;
pub use metadata::{extract_keywords, parse_frontmatter};
pub use normalizer::normalize;
