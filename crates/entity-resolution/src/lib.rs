pub mod canonicalizer;
pub mod cleaner;
pub mod resolver;
pub mod synonyms;

// Re-exports
pub use canonicalizer::canonicalize;
pub use cleaner::clean;
pub use resolver::{KnownEntity, ResolutionError, resolve};
pub use synonyms::{expand_abbreviations, get_synonym};
