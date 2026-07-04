//! Three-stage canonicalization pipeline.
//!
//! `Normalizer` (text normalization) -> `AliasResolver` (synonym/alias mapping)
//! -> `Canonicalizer` (composition). The default implementations delegate to
//! `reliq-entity-resolution`, but each stage is pluggable so future
//! language-specific normalization or domain-specific synonym dictionaries can
//! be swapped in without touching the pipeline.

use std::sync::Arc;

use crate::traits::{AliasResolver, CanonicalValue, Canonicalizer, Normalizer, ResolutionMethod};

/// Default normalizer delegating to entity-resolution's cleaner.
#[derive(Debug, Default, Clone, Copy)]
pub struct DefaultNormalizer;

impl Normalizer for DefaultNormalizer {
    fn normalize(&self, input: &str) -> String {
        reliq_entity_resolution::clean(input)
    }
}

/// Default alias resolver delegating to entity-resolution's synonym table.
#[derive(Debug, Default, Clone, Copy)]
pub struct DefaultAliasResolver;

impl AliasResolver for DefaultAliasResolver {
    fn resolve(&self, normalized: &str) -> (String, ResolutionMethod) {
        match reliq_entity_resolution::get_synonym(normalized) {
            Some(synonym) => (synonym.to_string(), ResolutionMethod::Synonym),
            None => (normalized.to_string(), ResolutionMethod::Normalization),
        }
    }
}

/// Default canonicalizer composing a normalizer and an alias resolver.
pub struct DefaultCanonicalizer {
    normalizer: Arc<dyn Normalizer>,
    alias_resolver: Arc<dyn AliasResolver>,
}

impl DefaultCanonicalizer {
    /// Composes a canonicalizer from the provided stages.
    #[must_use]
    pub fn new(normalizer: Arc<dyn Normalizer>, alias_resolver: Arc<dyn AliasResolver>) -> Self {
        Self {
            normalizer,
            alias_resolver,
        }
    }
}

impl Default for DefaultCanonicalizer {
    fn default() -> Self {
        Self::new(Arc::new(DefaultNormalizer), Arc::new(DefaultAliasResolver))
    }
}

impl Canonicalizer for DefaultCanonicalizer {
    fn canonicalize(&self, input: &str) -> CanonicalValue {
        let normalized = self.normalizer.normalize(input);
        let (canonical, resolve_method) = self.alias_resolver.resolve(&normalized);
        let resolver = if canonical == input {
            ResolutionMethod::ExactMatch
        } else {
            resolve_method
        };
        CanonicalValue {
            original: input.to_string(),
            canonical,
            resolver,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonicalization_is_deterministic() {
        let c = DefaultCanonicalizer::default();
        let a = c.canonicalize("ATM-WITDL-LMT");
        let b = c.canonicalize("ATM-WITDL-LMT");
        assert_eq!(a, b);
        assert_eq!(a.original, "ATM-WITDL-LMT");
    }

    #[test]
    fn synonym_resolution_reports_method() {
        let c = DefaultCanonicalizer::default();
        // "WITDL" resolves via synonym table to "WITHDRAWAL".
        let v = c.canonicalize("WITDL");
        assert_eq!(v.canonical, "WITHDRAWAL");
        assert_eq!(v.resolver, ResolutionMethod::Synonym);
    }
}
