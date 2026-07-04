pub mod cleaner;
pub mod synonyms;
pub mod canonicalizer;
pub mod resolver;

// Re-exports
pub use cleaner::clean;
pub use synonyms::{get_synonym, expand_abbreviations};
pub use canonicalizer::canonicalize;
pub use resolver::{resolve, KnownEntity, ResolutionError};
