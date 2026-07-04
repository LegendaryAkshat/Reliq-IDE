//! Pluggable persistence and intelligence traits for the memory layer.
//!
//! All persistence is accessed exclusively through these traits so that the
//! backend (SQLite today, Postgres/cloud later) can be swapped without touching
//! orchestration or runtime logic.

use std::fmt;
use std::str::FromStr;

use reliq_core::artifacts::{ArtifactId, ExecutionId, ImmutableArtifact};
use reliq_core::versions::ExecutionFingerprintId;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Result alias for all memory operations.
pub type Result<T> = std::result::Result<T, MemoryError>;

/// Backend-agnostic error taxonomy for memory operations.
///
/// Keeping this independent of any concrete backend prevents runtime logic from
/// having to inspect backend-specific error types.
#[derive(Debug, thiserror::Error)]
pub enum MemoryError {
    /// The requested entity does not exist.
    #[error("not found: {0}")]
    NotFound(String),
    /// The entity already exists and cannot be recreated.
    #[error("already exists: {0}")]
    AlreadyExists(String),
    /// A schema migration failed to apply.
    #[error("migration failed: {0}")]
    MigrationFailed(String),
    /// (De)serialization of a stored payload failed.
    #[error("serialization error: {0}")]
    Serialization(String),
    /// A database constraint (append-only, foreign key, etc.) was violated.
    #[error("constraint violation: {0}")]
    ConstraintViolation(String),
    /// The underlying storage backend is unavailable.
    #[error("storage unavailable: {0}")]
    StorageUnavailable(String),
}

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

        impl FromStr for $name {
            type Err = uuid::Error;
            fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
                Uuid::parse_str(s).map(Self)
            }
        }
    };
}

define_uuid_id!(
    /// Identifier for a verified/candidate fact.
    FactId
);
define_uuid_id!(
    /// Identifier for a provenance citation record.
    CitationId
);
define_uuid_id!(
    /// Identifier for a scientific observation produced during execution.
    ScientificObservationId
);

/// Lifecycle status of a fact.
///
/// Facts are append-only; the status column is the only mutable field, and it
/// may only advance through this lifecycle (never delete content).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FactStatus {
    /// Proposed but not yet verified.
    Candidate,
    /// Verified and active.
    Verified,
    /// Replaced by a newer, better fact.
    Superseded,
    /// Retired; no longer applicable.
    Deprecated,
}

impl FactStatus {
    /// Returns the stable string label used in storage.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            FactStatus::Candidate => "Candidate",
            FactStatus::Verified => "Verified",
            FactStatus::Superseded => "Superseded",
            FactStatus::Deprecated => "Deprecated",
        }
    }

    /// Parses a stored status label.
    #[must_use]
    pub fn from_label(label: &str) -> Option<Self> {
        match label {
            "Candidate" => Some(FactStatus::Candidate),
            "Verified" => Some(FactStatus::Verified),
            "Superseded" => Some(FactStatus::Superseded),
            "Deprecated" => Some(FactStatus::Deprecated),
            _ => None,
        }
    }
}

/// How a canonical value was resolved from its original form.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResolutionMethod {
    /// The original already equalled the canonical form.
    ExactMatch,
    /// Resolved via a known alias.
    Alias,
    /// Resolved via text normalization only.
    Normalization,
    /// Resolved via a synonym dictionary.
    Synonym,
    /// Resolved via an explicit manual override.
    ManualOverride,
}

/// A canonicalized value paired with its original text and how it was resolved.
///
/// Canonicalization preserves the original matched text alongside the canonical
/// version so audits can always trace back to what was observed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CanonicalValue {
    /// The original, unmodified text.
    pub original: String,
    /// The canonical form.
    pub canonical: String,
    /// How the canonical form was derived.
    pub resolver: ResolutionMethod,
}

/// A proposed fact derived from immutable artifacts, prior to verification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CandidateFact {
    /// Original subject text.
    pub original_subject: String,
    /// Canonical subject.
    pub canonical_subject: String,
    /// Original object text.
    pub original_object: String,
    /// Canonical object.
    pub canonical_object: String,
    /// The predicate linking subject and object.
    pub predicate: String,
    /// Confidence in basis points (0..=10000).
    pub confidence_bps: u16,
    /// The observations this candidate was derived from.
    pub source_observations: Vec<ScientificObservationId>,
}

/// A persisted, verified fact with full provenance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerifiedFact {
    /// Stable fact identifier.
    pub fact_id: FactId,
    /// The candidate this fact was derived from.
    pub candidate: CandidateFact,
    /// Current lifecycle status.
    pub status: FactStatus,
    /// Citations backing this fact.
    pub citations: Vec<CitationId>,
    /// The execution that produced this fact.
    pub execution_id: ExecutionId,
}

/// The outcome of merging a candidate fact into the knowledge base.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MergeOutcome {
    /// A brand-new fact was inserted.
    Inserted,
    /// An existing fact's confidence/citations were updated.
    Updated,
    /// A prior fact was superseded by this one.
    Superseded,
    /// The candidate duplicated an existing fact; no change.
    Duplicate,
}

/// The structured result of a deduplication merge.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FactMergeResult {
    /// The resulting verified fact.
    pub fact: VerifiedFact,
    /// What happened during the merge.
    pub outcome: MergeOutcome,
    /// Prior fact ids that were merged into this result.
    pub merged_from: Vec<FactId>,
}

/// A citation linking a fact to its supporting artifact and observation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Citation {
    /// Stable citation identifier.
    pub citation_id: CitationId,
    /// The fact this citation supports.
    pub fact_id: FactId,
    /// Free-form evidence payload (serialized as JSON in storage).
    pub evidence_json: String,
    /// The artifact this citation derives from.
    pub artifact_id: ArtifactId,
    /// The observation the citation derives from, when known.
    pub observation_id: Option<ScientificObservationId>,
    /// The execution that produced this citation.
    pub execution_id: ExecutionId,
}

/// A persisted execution run record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunRecord {
    /// The execution identifier.
    pub execution_id: ExecutionId,
    /// The plan hash, hex-encoded.
    pub plan_hash: String,
    /// The serialized execution manifest.
    pub manifest_json: String,
    /// Creation timestamp (RFC 3339).
    pub created_at: String,
    /// JSON serialized execution fingerprints produced in this run.
    #[serde(default)]
    pub execution_fingerprints: Vec<(ExecutionFingerprintId, String)>,
}

/// Persistence for execution runs.
pub trait ExecutionRepository: Send + Sync {
    /// Inserts a new run record. Fails if the run already exists.
    fn insert_run(&self, run: &RunRecord) -> Result<()>;
    /// Fetches a run by id.
    fn get_run(&self, id: &ExecutionId) -> Result<RunRecord>;
}

/// Persistence for immutable artifacts.
pub trait ArtifactRepository: Send + Sync {
    /// Stores an immutable artifact. Fails if the id already exists.
    fn store(&self, artifact: &ImmutableArtifact) -> Result<()>;
    /// Fetches an immutable artifact by id.
    fn get(&self, id: &ArtifactId) -> Result<ImmutableArtifact>;
    /// Looks up an artifact by fingerprint ID.
    fn lookup_fingerprint(
        &self,
        fingerprint_id: &ExecutionFingerprintId,
    ) -> Result<Option<ArtifactId>>;
}

/// Persistence for facts and their statuses.
pub trait KnowledgeRepository: Send + Sync {
    /// Inserts a new verified/candidate fact.
    fn insert_fact(&self, fact: &VerifiedFact) -> Result<()>;
    /// Fetches a fact by id.
    fn get_fact(&self, id: &FactId) -> Result<VerifiedFact>;
    /// Transitions a fact's status. Content is never modified.
    fn update_status(&self, id: &FactId, status: FactStatus) -> Result<()>;
    /// Finds facts matching a canonical triple.
    fn find_by_triple(
        &self,
        subject: &str,
        predicate: &str,
        object: &str,
    ) -> Result<Vec<VerifiedFact>>;
}

/// Persistence for provenance citations.
pub trait CitationRepository: Send + Sync {
    /// Inserts a citation.
    fn insert_citation(&self, citation: &Citation) -> Result<()>;
    /// Lists all citations backing a fact.
    fn citations_for_fact(&self, fact_id: &FactId) -> Result<Vec<Citation>>;
}

/// Abstract vector generation. Batch-first because most embedding backends
/// perform substantially better with batching.
#[async_trait::async_trait]
pub trait EmbeddingProvider: Send + Sync {
    /// Embeds a batch of texts, preserving input order.
    async fn embed_batch(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>>;
}

/// Stage 1 of canonicalization: text normalization.
pub trait Normalizer: Send + Sync {
    /// Normalizes raw text (casing, whitespace, punctuation).
    fn normalize(&self, input: &str) -> String;
}

/// Stage 2 of canonicalization: alias/synonym resolution.
pub trait AliasResolver: Send + Sync {
    /// Resolves a normalized term to its canonical alias, reporting the method.
    fn resolve(&self, normalized: &str) -> (String, ResolutionMethod);
}

/// Full canonicalization pipeline composing normalization and alias resolution.
pub trait Canonicalizer: Send + Sync {
    /// Produces a `CanonicalValue` preserving the original text.
    fn canonicalize(&self, input: &str) -> CanonicalValue;
}

/// Deduplicates candidate facts against existing knowledge.
pub trait Deduplicator: Send + Sync {
    /// Merges a candidate against existing facts, producing a structured result.
    ///
    /// `execution_id` attributes any newly produced fact to the current run.
    fn deduplicate(
        &self,
        candidate: &CandidateFact,
        existing: &[VerifiedFact],
        execution_id: ExecutionId,
    ) -> FactMergeResult;
}

/// Backend connection abstraction providing atomic transactions.
///
/// A closure-based transaction is used instead of an exposed transaction handle
/// so the guarantee (all-or-nothing) holds regardless of backend, while keeping
/// the trait object-safe.
pub trait MemoryStore: Send + Sync {
    /// Runs `work` inside a transaction, committing on `Ok` and rolling back on
    /// `Err`. Operations performed by the repository traits during `work`
    /// participate in the same transaction.
    fn transaction(&self, work: &mut dyn FnMut() -> Result<()>) -> Result<()>;
}

/// A record of a migration that has been applied.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppliedMigration {
    /// The migration version number.
    pub version: u32,
    /// The checksum of the applied migration content.
    pub checksum: String,
    /// When the migration was applied (RFC 3339).
    pub applied_at: String,
}

/// Formal migration execution abstraction (rather than raw SQL invocation).
pub trait MigrationRunner: Send + Sync {
    /// Applies all pending migrations, returning those newly applied.
    fn apply_pending(&self) -> Result<Vec<AppliedMigration>>;
    /// Returns the highest applied migration version, if any.
    fn current_version(&self) -> Result<Option<u32>>;
}

/// Read-only facade the runtime depends on to resolve reusable artifacts.
///
/// This decouples the runtime from concrete repositories, leaving room to add
/// logging, metrics, authorization, or distributed caching later.
pub trait MemoryFacade: Send + Sync {
    /// Loads an immutable artifact by id.
    fn load_artifact(&self, id: &ArtifactId) -> Result<ImmutableArtifact>;
}

/// Observability hooks for memory lifecycle events. Default no-ops make this a
/// zero-cost integration point until telemetry is wired in.
pub trait MemoryEventListener: Send + Sync {
    /// Fired after an artifact is durably stored.
    fn on_artifact_stored(&self, _id: &ArtifactId) {}
    /// Fired when a fact becomes verified.
    fn on_fact_verified(&self, _id: &FactId) {}
    /// Fired when a fact is superseded.
    fn on_fact_superseded(&self, _id: &FactId) {}
    /// Fired on a reuse cache hit.
    fn on_reuse_hit(&self, _id: &ArtifactId) {}
    /// Fired on a reuse cache miss.
    fn on_reuse_miss(&self, _fingerprint: &ExecutionFingerprintId) {}
}
