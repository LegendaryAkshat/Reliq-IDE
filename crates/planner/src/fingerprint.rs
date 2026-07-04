//! Execution fingerprints for deterministic reuse.
//!
//! A fingerprint captures every input that can affect a task's output. Two
//! executions with identical fingerprints are guaranteed to produce equivalent
//! artifacts, which makes fingerprint equality a sound basis for reuse.
//!
//! All hash fields must be derived from *canonical* serialization: `program_hash`
//! from normalized source/AST, `retrieval_context_hash` from a canonically
//! serialized retrieval context, and so on.

use reliq_core::artifacts::PlanHash;
use reliq_core::versions::{
    CanonicalFingerprint, CanonicalizerVersion, DeduplicatorVersion, EmbeddingProviderVersion,
    ExecutionFingerprintId, FingerprintSchemaVersion, KnowledgeVersion, PlannerConfigHash,
    PlannerVersion, ProgramHash, PromptVersion, ProviderVersion, RetrievalContextHash,
    SchemaVersion, SdkVersion,
};
use serde::{Deserialize, Serialize};

/// The current fingerprint schema version. Bumping this cleanly invalidates all
/// prior caches without relying on per-field comparisons.
pub const CURRENT_FINGERPRINT_SCHEMA_VERSION: &str = "1";

/// Versions of the knowledge-synthesis components that influenced a result.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FingerprintKnowledgeSnapshot {
    /// Knowledge base version.
    pub version: KnowledgeVersion,
    /// Canonicalizer version.
    pub canonicalizer_version: CanonicalizerVersion,
    /// Deduplicator version.
    pub deduplicator_version: DeduplicatorVersion,
    /// Embedding provider version.
    pub embedding_provider_version: EmbeddingProviderVersion,
}

/// A complete, canonical fingerprint of everything that determines a task's
/// output.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ExecutionFingerprint {
    /// The schema version of this fingerprint structure.
    pub fingerprint_schema_version: FingerprintSchemaVersion,
    /// Hash of the normalized program/source.
    pub program_hash: ProgramHash,
    /// Hash of the canonically serialized retrieval context.
    pub retrieval_context_hash: RetrievalContextHash,
    /// Planner engine version.
    pub planner_version: PlannerVersion,
    /// Planner configuration hash.
    pub planner_config_hash: PlannerConfigHash,
    /// Hash of the executed plan.
    pub plan_hash: PlanHash,
    /// Prompt template version.
    pub prompt_version: PromptVersion,
    /// Output schema version.
    pub schema_version: SchemaVersion,
    /// Agent SDK version.
    pub sdk_version: SdkVersion,
    /// LLM provider version.
    pub provider_version: ProviderVersion,
    /// Knowledge component versions.
    pub knowledge_snapshot: FingerprintKnowledgeSnapshot,
}

impl CanonicalFingerprint for ExecutionFingerprint {
    fn canonical_bytes(&self) -> Vec<u8> {
        // Deterministic, field-ordered serialization. Version/hash values never
        // contain newlines, so newline framing is unambiguous.
        let mut s = String::new();
        let mut push = |field: &str| {
            s.push_str(field);
            s.push('\n');
        };
        push(self.fingerprint_schema_version.as_str());
        push(self.program_hash.as_str());
        push(self.retrieval_context_hash.as_str());
        push(self.planner_version.as_str());
        push(self.planner_config_hash.as_str());
        push(&self.plan_hash.to_hex());
        push(self.prompt_version.as_str());
        push(self.schema_version.as_str());
        push(self.sdk_version.as_str());
        push(self.provider_version.as_str());
        push(self.knowledge_snapshot.version.as_str());
        push(self.knowledge_snapshot.canonicalizer_version.as_str());
        push(self.knowledge_snapshot.deduplicator_version.as_str());
        push(self.knowledge_snapshot.embedding_provider_version.as_str());
        s.into_bytes()
    }
}

impl ExecutionFingerprint {
    /// Computes the canonical digest identifying this fingerprint.
    ///
    /// The runtime can compare a single [`ExecutionFingerprintId`] for fast
    /// lookups while keeping the structured representation for diagnostics.
    #[must_use]
    pub fn to_id(&self) -> ExecutionFingerprintId {
        self.fingerprint_id()
    }
}

/// Builder for [`ExecutionFingerprint`] that fails loudly when a field is
/// forgotten as the fingerprint evolves.
#[derive(Debug, Default, Clone)]
pub struct ExecutionFingerprintBuilder {
    program_hash: Option<ProgramHash>,
    retrieval_context_hash: Option<RetrievalContextHash>,
    planner_version: Option<PlannerVersion>,
    planner_config_hash: Option<PlannerConfigHash>,
    plan_hash: Option<PlanHash>,
    prompt_version: Option<PromptVersion>,
    schema_version: Option<SchemaVersion>,
    sdk_version: Option<SdkVersion>,
    provider_version: Option<ProviderVersion>,
    knowledge_snapshot: Option<FingerprintKnowledgeSnapshot>,
    fingerprint_schema_version: Option<FingerprintSchemaVersion>,
}

impl ExecutionFingerprintBuilder {
    /// Creates an empty builder.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Overrides the fingerprint schema version (defaults to the current one).
    #[must_use]
    pub fn fingerprint_schema_version(mut self, v: FingerprintSchemaVersion) -> Self {
        self.fingerprint_schema_version = Some(v);
        self
    }

    /// Sets the program hash.
    #[must_use]
    pub fn program_hash(mut self, v: ProgramHash) -> Self {
        self.program_hash = Some(v);
        self
    }

    /// Sets the retrieval context hash.
    #[must_use]
    pub fn retrieval_context_hash(mut self, v: RetrievalContextHash) -> Self {
        self.retrieval_context_hash = Some(v);
        self
    }

    /// Sets the planner version.
    #[must_use]
    pub fn planner_version(mut self, v: PlannerVersion) -> Self {
        self.planner_version = Some(v);
        self
    }

    /// Sets the planner config hash.
    #[must_use]
    pub fn planner_config_hash(mut self, v: PlannerConfigHash) -> Self {
        self.planner_config_hash = Some(v);
        self
    }

    /// Sets the plan hash.
    #[must_use]
    pub fn plan_hash(mut self, v: PlanHash) -> Self {
        self.plan_hash = Some(v);
        self
    }

    /// Sets the prompt version.
    #[must_use]
    pub fn prompt_version(mut self, v: PromptVersion) -> Self {
        self.prompt_version = Some(v);
        self
    }

    /// Sets the schema version.
    #[must_use]
    pub fn schema_version(mut self, v: SchemaVersion) -> Self {
        self.schema_version = Some(v);
        self
    }

    /// Sets the SDK version.
    #[must_use]
    pub fn sdk_version(mut self, v: SdkVersion) -> Self {
        self.sdk_version = Some(v);
        self
    }

    /// Sets the provider version.
    #[must_use]
    pub fn provider_version(mut self, v: ProviderVersion) -> Self {
        self.provider_version = Some(v);
        self
    }

    /// Sets the knowledge snapshot.
    #[must_use]
    pub fn knowledge_snapshot(mut self, v: FingerprintKnowledgeSnapshot) -> Self {
        self.knowledge_snapshot = Some(v);
        self
    }

    /// Builds the fingerprint, erroring if any required field is missing.
    ///
    /// # Errors
    /// Returns an error naming the first missing field.
    pub fn build(self) -> Result<ExecutionFingerprint, anyhow::Error> {
        macro_rules! required {
            ($field:ident) => {
                self.$field.ok_or_else(|| {
                    anyhow::anyhow!(concat!("missing fingerprint field: ", stringify!($field)))
                })?
            };
        }

        Ok(ExecutionFingerprint {
            fingerprint_schema_version: self.fingerprint_schema_version.unwrap_or_else(|| {
                FingerprintSchemaVersion::new(CURRENT_FINGERPRINT_SCHEMA_VERSION)
            }),
            program_hash: required!(program_hash),
            retrieval_context_hash: required!(retrieval_context_hash),
            planner_version: required!(planner_version),
            planner_config_hash: required!(planner_config_hash),
            plan_hash: required!(plan_hash),
            prompt_version: required!(prompt_version),
            schema_version: required!(schema_version),
            sdk_version: required!(sdk_version),
            provider_version: required!(provider_version),
            knowledge_snapshot: required!(knowledge_snapshot),
        })
    }
}
