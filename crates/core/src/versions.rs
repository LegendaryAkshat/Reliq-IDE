//! Strongly-typed version and hash wrappers shared across the platform.
//!
//! These newtypes keep version and hash semantics explicit at call sites,
//! preventing accidental mixing of unrelated string values (for example,
//! passing a prompt version where a schema version is expected).

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::artifacts::HashAlgorithm;

/// Defines a `String`-backed strongly-typed version/hash wrapper.
macro_rules! define_version_wrapper {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(
            Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
        )]
        #[serde(transparent)]
        pub struct $name(pub String);

        impl $name {
            /// Creates a new wrapper from any string-like value.
            pub fn new(value: impl Into<String>) -> Self {
                Self(value.into())
            }

            /// Returns the inner string slice.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}", self.0)
            }
        }

        impl From<String> for $name {
            fn from(s: String) -> Self {
                Self(s)
            }
        }

        impl From<&str> for $name {
            fn from(s: &str) -> Self {
                Self(s.to_string())
            }
        }

        impl AsRef<str> for $name {
            fn as_ref(&self) -> &str {
                &self.0
            }
        }
    };
}

define_version_wrapper!(
    /// Version of the planning engine.
    PlannerVersion
);
define_version_wrapper!(
    /// Version of an output schema.
    SchemaVersion
);
define_version_wrapper!(
    /// Version of the agent SDK.
    SdkVersion
);
define_version_wrapper!(
    /// Version of the knowledge base.
    KnowledgeVersion
);
define_version_wrapper!(
    /// Version of the LLM provider integration.
    ProviderVersion
);
define_version_wrapper!(
    /// Version of the canonicalizer implementation.
    CanonicalizerVersion
);
define_version_wrapper!(
    /// Version of the deduplicator implementation.
    DeduplicatorVersion
);
define_version_wrapper!(
    /// Version of the embedding provider implementation.
    EmbeddingProviderVersion
);
define_version_wrapper!(
    /// Hash of the normalized program/source semantic unit.
    ProgramHash
);
define_version_wrapper!(
    /// Hash of the canonically serialized retrieval context.
    RetrievalContextHash
);
define_version_wrapper!(
    /// Version of a prompt template.
    PromptVersion
);
define_version_wrapper!(
    /// Hash of the planner configuration.
    PlannerConfigHash
);
define_version_wrapper!(
    /// Version of the execution fingerprint schema itself.
    FingerprintSchemaVersion
);
define_version_wrapper!(
    /// Version of the migration metadata format.
    MigrationFormatVersion
);

/// A canonical digest uniquely identifying an execution fingerprint.
///
/// This is a fixed-size digest rather than a free-form string so that only
/// values produced by canonical hashing can be treated as valid fingerprint
/// identifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ExecutionFingerprintId {
    /// The algorithm used to produce the digest.
    pub algorithm: HashAlgorithm,
    /// The raw 32-byte digest.
    pub digest: [u8; 32],
}

impl ExecutionFingerprintId {
    /// Computes a fingerprint id by hashing canonical bytes with SHA-256.
    #[must_use]
    pub fn from_canonical_bytes(bytes: &[u8]) -> Self {
        use sha2::{Digest, Sha256};
        let mut hasher = Sha256::new();
        hasher.update(bytes);
        let digest = hasher.finalize();
        let mut arr = [0u8; 32];
        arr.copy_from_slice(&digest);
        Self {
            algorithm: HashAlgorithm::Sha256,
            digest: arr,
        }
    }

    /// Returns the hex-encoded digest.
    #[must_use]
    pub fn to_hex(self) -> String {
        hex::encode(self.digest)
    }
}

impl fmt::Display for ExecutionFingerprintId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_hex())
    }
}

/// A trait for producing the canonical byte representation of an execution
/// fingerprint. The builder, cache lookup, `to_id()`, and diagnostics all rely
/// on this single serialization contract.
pub trait CanonicalFingerprint {
    /// Returns the canonical bytes for hashing.
    fn canonical_bytes(&self) -> Vec<u8>;

    /// Computes the fingerprint id from the canonical bytes.
    fn fingerprint_id(&self) -> ExecutionFingerprintId {
        ExecutionFingerprintId::from_canonical_bytes(&self.canonical_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrapper_ordering_and_asref() {
        let a = SchemaVersion::new("1.0.0");
        let b = SchemaVersion::from("2.0.0");
        assert!(a < b);
        assert_eq!(a.as_ref(), "1.0.0");
        assert_eq!(SchemaVersion::default(), SchemaVersion(String::new()));
    }

    #[test]
    fn fingerprint_id_is_deterministic() {
        let a = ExecutionFingerprintId::from_canonical_bytes(b"abc");
        let b = ExecutionFingerprintId::from_canonical_bytes(b"abc");
        let c = ExecutionFingerprintId::from_canonical_bytes(b"abd");
        assert_eq!(a, b);
        assert_ne!(a, c);
    }
}
