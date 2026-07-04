//! Immutable execution artifacts, manifests, and canonical plan hashing.
//!
//! These types are shared across the planner, runtime, and memory layers.
//! They live in `reliq-core` to prevent cyclic dependencies between crates
//! that must agree on artifact identity and provenance.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use uuid::Uuid;

/// Defines a UUID-backed strongly-typed identifier.
macro_rules! define_uuid_id {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub Uuid);

        impl $name {
            /// Creates a new random identifier.
            #[must_use]
            pub fn new() -> Self {
                Self(Uuid::new_v4())
            }

            /// Returns the nil identifier.
            #[must_use]
            pub fn nil() -> Self {
                Self(Uuid::nil())
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}", self.0)
            }
        }

        impl From<Uuid> for $name {
            fn from(uuid: Uuid) -> Self {
                Self(uuid)
            }
        }

        impl FromStr for $name {
            type Err = uuid::Error;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                Uuid::parse_str(s).map(Self)
            }
        }
    };
}

define_uuid_id!(
    /// A strongly-typed identifier for an immutable execution artifact.
    ArtifactId
);
define_uuid_id!(
    /// A strongly-typed identifier for a single execution run.
    ExecutionId
);

/// The hashing algorithm used to compute canonical digests.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HashAlgorithm {
    /// SHA-256 algorithm.
    Sha256,
}

/// A trait for extracting the canonical byte representation of an object for
/// deterministic hashing, when the object itself implements the logic.
pub trait CanonicalSerialize {
    /// Returns the canonical bytes.
    fn canonical_bytes(&self) -> Vec<u8>;
}

/// A trait for separating the concern of canonical serialization from the
/// domain objects themselves.
pub trait CanonicalSerializer<T: ?Sized>: Send + Sync {
    /// Returns the canonical bytes for the given value.
    fn canonical_bytes(&self, value: &T) -> Vec<u8>;
}

/// A deterministic, canonical hash of a planning component.
///
/// **Invariant**: `PlanHash` explicitly excludes ephemeral metadata (like
/// execution time, local paths, or generation timestamps). It is purely a
/// function of the canonical bytes.
///
/// **Compatibility Guarantee**: The internal digest remains `[u8; 32]` but
/// serializes to a hex string for API compatibility.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PlanHash {
    /// The algorithm used.
    pub algorithm: HashAlgorithm,
    /// The raw 32-byte digest.
    pub digest: [u8; 32],
}

impl PlanHash {
    /// Returns the hex-encoded digest.
    #[must_use]
    pub fn to_hex(self) -> String {
        hex::encode(self.digest)
    }

    /// Computes a canonical hash from an object implementing `CanonicalSerialize`.
    #[must_use]
    pub fn compute(data: &(impl CanonicalSerialize + ?Sized)) -> Self {
        Self::compute_from_bytes(&data.canonical_bytes())
    }

    /// Computes a canonical hash using an explicit serializer.
    #[must_use]
    pub fn compute_with<T: ?Sized>(data: &T, serializer: &impl CanonicalSerializer<T>) -> Self {
        Self::compute_from_bytes(&serializer.canonical_bytes(data))
    }

    fn compute_from_bytes(bytes: &[u8]) -> Self {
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
}

impl Serialize for PlanHash {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        #[derive(Serialize)]
        struct PlanHashSer<'a> {
            algorithm: HashAlgorithm,
            digest: &'a str,
        }

        let hex_digest = hex::encode(self.digest);
        let ser = PlanHashSer {
            algorithm: self.algorithm,
            digest: &hex_digest,
        };
        ser.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for PlanHash {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct PlanHashDeser {
            algorithm: HashAlgorithm,
            digest: String,
        }

        let deser = PlanHashDeser::deserialize(deserializer)?;
        let bytes = hex::decode(&deser.digest).map_err(serde::de::Error::custom)?;
        if bytes.len() != 32 {
            return Err(serde::de::Error::custom(
                "invalid digest length, expected 32 bytes",
            ));
        }
        let mut digest = [0u8; 32];
        digest.copy_from_slice(&bytes);

        Ok(Self {
            algorithm: deser.algorithm,
            digest,
        })
    }
}

/// Trace for a single agent execution step.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionTrace {
    /// The SDK version that produced this trace.
    pub sdk_version: String,
    /// The provider name.
    pub provider: String,
    /// The model used.
    pub model: String,
    /// The sampling temperature.
    pub temperature: f32,
    /// Total token usage.
    pub token_usage: usize,
    /// Latency in milliseconds.
    pub latency_ms: u64,
    /// Number of retries performed.
    pub retries: usize,
    /// Number of cache hits.
    pub cache_hits: usize,
    /// The agent version.
    pub agent_version: String,
    /// The schema version.
    pub schema_version: String,
    /// The prompt version.
    pub prompt_version: String,
    /// Hash of the constructed context.
    pub context_hash: String,
    /// Hash of the rendered prompt.
    pub prompt_hash: String,
    /// Hash of the provider response.
    pub response_hash: String,
}

/// An audit manifest for a single immutable execution artifact.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactManifest {
    /// The strongly-typed artifact identifier.
    pub artifact_id: ArtifactId,
    /// The artifact type discriminator.
    pub artifact_type: String,
    /// The schema version.
    pub schema_version: String,
    /// The producing agent id.
    pub producer_agent: String,
    /// The producing agent version.
    pub producer_version: String,
    /// The execution run that produced this artifact.
    pub execution_id: ExecutionId,
    /// When the artifact was created.
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// Content integrity hash.
    pub content_hash: String,
    /// Parent artifacts consumed to produce this artifact.
    ///
    /// Represented as scoped store keys for now; will migrate to typed
    /// `ArtifactId`s in a later phase.
    pub parent_artifacts: Vec<String>,
    /// The execution fingerprint that produced this artifact, when available.
    ///
    /// Linking artifacts to the exact fingerprint that produced them provides
    /// a strong provenance chain for reuse auditing.
    #[serde(default)]
    pub execution_fingerprint: Option<crate::versions::ExecutionFingerprintId>,
}

/// An immutable, auditable execution artifact.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImmutableArtifact {
    /// The audit manifest.
    pub manifest: ArtifactManifest,
    /// The artifact content payload.
    pub content: serde_json::Value,
}

/// Execution manifest capturing observability metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionManifest {
    /// The canonical hash of the executed plan.
    pub plan_hash: Option<PlanHash>,
    /// The execution run identifier.
    pub execution_id: ExecutionId,
    /// Per-stage execution traces.
    pub traces: Vec<ExecutionTrace>,
    /// Total execution time in milliseconds.
    pub total_execution_time_ms: u64,
}

impl Default for ExecutionManifest {
    fn default() -> Self {
        Self::new()
    }
}

impl ExecutionManifest {
    /// Creates a new execution manifest with a fresh execution id.
    #[must_use]
    pub fn new() -> Self {
        Self {
            plan_hash: None,
            execution_id: ExecutionId::new(),
            traces: Vec::new(),
            total_execution_time_ms: 0,
        }
    }

    /// Appends an execution trace.
    pub fn add_trace(&mut self, trace: ExecutionTrace) {
        self.traces.push(trace);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Bytes(Vec<u8>);
    impl CanonicalSerialize for Bytes {
        fn canonical_bytes(&self) -> Vec<u8> {
            self.0.clone()
        }
    }

    #[test]
    fn plan_hash_is_deterministic() {
        let a = PlanHash::compute(&Bytes(vec![1, 2, 3]));
        let b = PlanHash::compute(&Bytes(vec![1, 2, 3]));
        let c = PlanHash::compute(&Bytes(vec![1, 2, 4]));
        assert_eq!(a, b);
        assert_ne!(a, c);
    }

    #[test]
    fn plan_hash_roundtrips_through_json() {
        let hash = PlanHash::compute(&Bytes(vec![9, 9, 9]));
        let json = serde_json::to_string(&hash).unwrap();
        let back: PlanHash = serde_json::from_str(&json).unwrap();
        assert_eq!(hash, back);
    }

    #[test]
    fn artifact_id_roundtrips() {
        let id = ArtifactId::new();
        let json = serde_json::to_string(&id).unwrap();
        let back: ArtifactId = serde_json::from_str(&json).unwrap();
        assert_eq!(id, back);
    }
}
