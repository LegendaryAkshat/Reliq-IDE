//! # reliq-memory
//!
//! The long-term memory layer for the RELIQ platform (Phase 8).
//!
//! Responsibilities:
//! - Durable, append-only persistence of execution runs, immutable artifacts,
//!   verified facts, and provenance citations (via pluggable repositories).
//! - Knowledge synthesis: canonicalization, deduplication, and embedding of
//!   facts derived from artifacts.
//! - A read-only [`MemoryFacade`] the runtime uses to resolve reusable artifacts.
//!
//! [`MemoryService`] is a pure orchestrator: every repository and intelligence
//! component is injected as a trait object, so backends and algorithms can be
//! swapped without touching orchestration or runtime code.

#![allow(dead_code)]
pub mod intelligence;
pub mod store;
pub mod traits;

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use reliq_core::artifacts::{ArtifactId, ExecutionId, ImmutableArtifact};
use serde::{Deserialize, Serialize};

pub use traits::{
    AliasResolver, AppliedMigration, ArtifactRepository, CandidateFact, CanonicalValue,
    Canonicalizer, Citation, CitationId, CitationRepository, Deduplicator, EmbeddingProvider,
    ExecutionRepository, FactId, FactMergeResult, FactStatus, KnowledgeRepository, MemoryError,
    MemoryEventListener, MemoryFacade, MemoryStore, MergeOutcome, MigrationRunner, Normalizer,
    ResolutionMethod, Result, RunRecord, ScientificObservationId, VerifiedFact,
};

use intelligence::{DefaultCanonicalizer, DefaultDeduplicator, HashEmbeddingProvider};
use store::SqliteMemoryStore;

/// Summary row for the execution memory runs list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunSummary {
    pub execution_id: String,
    pub plan_hash: String,
    pub created_at: String,
}

/// Summary row for the execution artifacts list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactSummary {
    pub artifact_id: String,
    pub execution_id: String,
    pub artifact_type: String,
    pub content_hash: String,
    pub created_at: String,
}

/// Database status for diagnostics and settings surfaces.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryDbStatus {
    pub ready: bool,
    pub db_path: String,
    pub migration_version: Option<u32>,
    pub run_count: usize,
    pub artifact_count: usize,
    pub fact_count: usize,
    pub reuse_entry_count: usize,
    #[serde(default)]
    pub facts_by_status: std::collections::BTreeMap<String, usize>,
}

/// Metrics from the most recent agent execution for a project.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LastExecutionMetrics {
    pub execution_state: String,
    pub tasks_reused: usize,
    pub tasks_executed: usize,
    pub tasks_skipped: usize,
    pub fingerprint_misses: usize,
    pub cache_hits: usize,
    pub artifacts_loaded: usize,
    pub stages_executed: usize,
    pub execution_id: Option<String>,
}

/// A unit of deferred knowledge synthesis for a stored artifact.
///
/// Jobs are enqueued when an artifact is persisted and drained by the knowledge
/// worker. Draining can run in the background or synchronously (tests that need
/// immediate knowledge availability call [`MemoryService::process_pending_jobs`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeJob {
    /// The artifact whose knowledge should be synthesized.
    pub artifact_id: ArtifactId,
    /// The execution that produced the artifact.
    pub execution_id: ExecutionId,
    /// Candidate facts extracted from the artifact awaiting canonicalization
    /// and deduplication.
    pub candidates: Vec<CandidateFact>,
}

/// A no-op memory event listener.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoopEventListener;

impl MemoryEventListener for NoopEventListener {}

/// Pure orchestrator over pluggable repositories and intelligence components.
#[derive(Clone)]
pub struct MemoryService {
    /// Immutable artifact persistence.
    pub artifact_repo: Arc<dyn ArtifactRepository>,
    /// Execution run persistence.
    pub execution_repo: Arc<dyn ExecutionRepository>,
    /// Fact persistence.
    pub knowledge_repo: Arc<dyn KnowledgeRepository>,
    /// Citation persistence.
    pub citation_repo: Arc<dyn CitationRepository>,
    /// Vector embedding backend.
    pub embedding_provider: Arc<dyn EmbeddingProvider>,
    /// Canonicalization pipeline.
    pub canonicalizer: Arc<dyn Canonicalizer>,
    /// Fact deduplicator.
    pub deduplicator: Arc<dyn Deduplicator>,
    /// Transactional store used to make knowledge jobs atomic.
    store: Arc<dyn MemoryStore>,
    /// Observability listener.
    listener: Arc<dyn MemoryEventListener>,
    /// Pending knowledge jobs.
    jobs: Arc<Mutex<VecDeque<KnowledgeJob>>>,
    /// SQLite backend when using the default store implementation.
    sqlite: Option<Arc<SqliteMemoryStore>>,
    /// On-disk database path when opened from a file.
    db_path: Option<PathBuf>,
    /// Metrics from the last coordinated agent execution.
    last_metrics: Arc<Mutex<Option<LastExecutionMetrics>>>,
}

impl MemoryService {
    /// Constructs a service from explicit components.
    #[allow(clippy::too_many_arguments)]
    #[must_use]
    pub fn new(
        artifact_repo: Arc<dyn ArtifactRepository>,
        execution_repo: Arc<dyn ExecutionRepository>,
        knowledge_repo: Arc<dyn KnowledgeRepository>,
        citation_repo: Arc<dyn CitationRepository>,
        embedding_provider: Arc<dyn EmbeddingProvider>,
        canonicalizer: Arc<dyn Canonicalizer>,
        deduplicator: Arc<dyn Deduplicator>,
        store: Arc<dyn MemoryStore>,
        listener: Arc<dyn MemoryEventListener>,
    ) -> Self {
        Self {
            artifact_repo,
            execution_repo,
            knowledge_repo,
            citation_repo,
            embedding_provider,
            canonicalizer,
            deduplicator,
            store,
            listener,
            jobs: Arc::new(Mutex::new(VecDeque::new())),
            sqlite: None,
            db_path: None,
            last_metrics: Arc::new(Mutex::new(None)),
        }
    }

    fn from_sqlite_store(store: Arc<SqliteMemoryStore>, db_path: Option<PathBuf>) -> Self {
        Self {
            artifact_repo: store.clone(),
            execution_repo: store.clone(),
            knowledge_repo: store.clone(),
            citation_repo: store.clone(),
            embedding_provider: Arc::new(HashEmbeddingProvider::new()),
            canonicalizer: Arc::new(DefaultCanonicalizer::default()),
            deduplicator: Arc::new(DefaultDeduplicator),
            store: store.clone(),
            listener: Arc::new(NoopEventListener),
            jobs: Arc::new(Mutex::new(VecDeque::new())),
            sqlite: Some(store),
            db_path,
            last_metrics: Arc::new(Mutex::new(None)),
        }
    }

    /// Wires a service backed by an in-memory SQLite store with default
    /// intelligence components. Useful for tests and local development.
    ///
    /// # Errors
    /// Returns an error if the store cannot be created.
    pub fn in_memory() -> Result<Self> {
        let store = Arc::new(SqliteMemoryStore::new_in_memory()?);
        Ok(Self::from_sqlite_store(store, None))
    }

    /// Opens a file-backed memory database at `path`, creating parent dirs as needed.
    ///
    /// # Errors
    /// Returns an error if the store cannot be opened or migrated.
    pub fn open_file(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| MemoryError::StorageUnavailable(format!("create memory dir: {e}")))?;
        }
        let store = Arc::new(SqliteMemoryStore::open(
            path.to_str()
                .ok_or_else(|| MemoryError::StorageUnavailable("invalid db path".into()))?,
        )?);
        Ok(Self::from_sqlite_store(store, Some(path.to_path_buf())))
    }

    /// Returns the on-disk database path when known.
    #[must_use]
    pub fn db_path(&self) -> Option<&Path> {
        self.db_path.as_deref()
    }

    /// Returns aggregate database status for diagnostics.
    ///
    /// # Errors
    /// Returns an error if status queries fail or the backend is not SQLite.
    pub fn status(&self) -> Result<MemoryDbStatus> {
        let sqlite = self
            .sqlite
            .as_ref()
            .ok_or_else(|| MemoryError::StorageUnavailable("sqlite backend required".into()))?;
        sqlite.db_status(self.db_path.as_deref())
    }

    /// Lists recent execution runs.
    ///
    /// # Errors
    /// Returns an error if the query fails.
    pub fn list_runs(&self, limit: usize) -> Result<Vec<RunSummary>> {
        let sqlite = self
            .sqlite
            .as_ref()
            .ok_or_else(|| MemoryError::StorageUnavailable("sqlite backend required".into()))?;
        sqlite.list_runs(limit)
    }

    /// Lists execution artifacts, optionally filtered by a search substring.
    ///
    /// # Errors
    /// Returns an error if the query fails.
    pub fn list_artifacts(
        &self,
        limit: usize,
        search: Option<&str>,
    ) -> Result<Vec<ArtifactSummary>> {
        let sqlite = self
            .sqlite
            .as_ref()
            .ok_or_else(|| MemoryError::StorageUnavailable("sqlite backend required".into()))?;
        sqlite.list_artifacts(limit, search)
    }

    /// Clears fingerprint reuse mappings without deleting immutable artifacts.
    ///
    /// # Errors
    /// Returns an error if deletion fails.
    pub fn clear_reuse_cache(&self) -> Result<u64> {
        let sqlite = self
            .sqlite
            .as_ref()
            .ok_or_else(|| MemoryError::StorageUnavailable("sqlite backend required".into()))?;
        sqlite.clear_reuse_cache()
    }

    /// Stores metrics from the most recent agent execution.
    pub fn set_last_execution_metrics(&self, metrics: LastExecutionMetrics) {
        *self
            .last_metrics
            .lock()
            .expect("last_metrics mutex poisoned") = Some(metrics);
    }

    /// Returns metrics from the most recent agent execution, if any.
    #[must_use]
    pub fn last_execution_metrics(&self) -> Option<LastExecutionMetrics> {
        self.last_metrics
            .lock()
            .expect("last_metrics mutex poisoned")
            .clone()
    }

    /// Persists a run record.
    ///
    /// # Errors
    /// Returns an error if persistence fails.
    pub fn store_run(&self, run: &RunRecord) -> Result<()> {
        self.execution_repo.insert_run(run)
    }

    /// Persists an immutable artifact and notifies listeners.
    ///
    /// # Errors
    /// Returns an error if persistence fails.
    pub fn store_artifact(&self, artifact: &ImmutableArtifact) -> Result<()> {
        self.artifact_repo.store(artifact)?;
        self.listener
            .on_artifact_stored(&artifact.manifest.artifact_id);
        Ok(())
    }

    /// Enqueues a knowledge synthesis job.
    pub fn enqueue_knowledge_job(&self, job: KnowledgeJob) {
        self.jobs
            .lock()
            .expect("jobs mutex poisoned")
            .push_back(job);
    }

    /// Drains and processes all pending knowledge jobs synchronously,
    /// returning the merge results in job order.
    ///
    /// # Errors
    /// Returns an error if any job fails to persist.
    pub fn process_pending_jobs(&self) -> Result<Vec<FactMergeResult>> {
        let mut all = Vec::new();
        loop {
            let job = {
                let mut q = self.jobs.lock().expect("jobs mutex poisoned");
                q.pop_front()
            };
            match job {
                Some(job) => all.extend(self.process_job(&job)?),
                None => break,
            }
        }
        Ok(all)
    }

    /// Processes a single knowledge job atomically:
    /// canonicalize -> deduplicate -> store facts -> store citations.
    ///
    /// # Errors
    /// Returns an error if persistence fails; the whole job is rolled back.
    pub fn process_job(&self, job: &KnowledgeJob) -> Result<Vec<FactMergeResult>> {
        let mut results = Vec::new();
        let results_ref = &mut results;
        self.store.transaction(&mut || {
            *results_ref = self.run_job(job)?;
            Ok(())
        })?;
        Ok(results)
    }

    fn run_job(&self, job: &KnowledgeJob) -> Result<Vec<FactMergeResult>> {
        let mut results = Vec::new();
        for candidate in &job.candidates {
            let mut c = candidate.clone();
            let cs = self.canonicalizer.canonicalize(&c.original_subject);
            let co = self.canonicalizer.canonicalize(&c.original_object);
            c.canonical_subject = cs.canonical;
            c.canonical_object = co.canonical;

            let existing = self.knowledge_repo.find_by_triple(
                &c.canonical_subject,
                &c.predicate,
                &c.canonical_object,
            )?;
            let merge = self
                .deduplicator
                .deduplicate(&c, &existing, job.execution_id);

            match merge.outcome {
                MergeOutcome::Inserted | MergeOutcome::Superseded => {
                    self.knowledge_repo.insert_fact(&merge.fact)?;
                    for prior in &merge.merged_from {
                        self.knowledge_repo
                            .update_status(prior, FactStatus::Superseded)?;
                        self.listener.on_fact_superseded(prior);
                    }
                    self.persist_citations(job, &merge.fact)?;
                    self.listener.on_fact_verified(&merge.fact.fact_id);
                }
                MergeOutcome::Updated | MergeOutcome::Duplicate => {}
            }
            results.push(merge);
        }
        Ok(results)
    }

    fn persist_citations(&self, job: &KnowledgeJob, fact: &VerifiedFact) -> Result<()> {
        if fact.candidate.source_observations.is_empty() {
            let citation = Citation {
                citation_id: CitationId::new(),
                fact_id: fact.fact_id,
                evidence_json: "{}".to_string(),
                artifact_id: job.artifact_id,
                observation_id: None,
                execution_id: job.execution_id,
            };
            self.citation_repo.insert_citation(&citation)?;
        } else {
            for obs in &fact.candidate.source_observations {
                let citation = Citation {
                    citation_id: CitationId::new(),
                    fact_id: fact.fact_id,
                    evidence_json: "{}".to_string(),
                    artifact_id: job.artifact_id,
                    observation_id: Some(*obs),
                    execution_id: job.execution_id,
                };
                self.citation_repo.insert_citation(&citation)?;
            }
        }
        Ok(())
    }
}

impl MemoryFacade for MemoryService {
    fn load_artifact(&self, id: &ArtifactId) -> Result<ImmutableArtifact> {
        self.artifact_repo.get(id)
    }
}

impl reliq_planner::traits::ReuseLookup for MemoryService {
    fn lookup(
        &self,
        fingerprint: &reliq_planner::fingerprint::ExecutionFingerprint,
    ) -> Option<ArtifactId> {
        self.artifact_repo
            .lookup_fingerprint(&fingerprint.to_id())
            .unwrap_or(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate(subject: &str, object: &str, conf: u16) -> CandidateFact {
        CandidateFact {
            original_subject: subject.into(),
            canonical_subject: String::new(),
            original_object: object.into(),
            canonical_object: String::new(),
            predicate: "RELATES_TO".into(),
            confidence_bps: conf,
            source_observations: Vec::new(),
        }
    }

    #[test]
    fn end_to_end_knowledge_synthesis() {
        let svc = MemoryService::in_memory().unwrap();
        let execution_id = ExecutionId::new();
        let artifact_id = ArtifactId::new();

        svc.store_run(&RunRecord {
            execution_id,
            plan_hash: "deadbeef".into(),
            manifest_json: "{}".into(),
            created_at: chrono::Utc::now().to_rfc3339(),
            execution_fingerprints: vec![],
        })
        .unwrap();

        svc.store_artifact(&ImmutableArtifact {
            manifest: reliq_core::artifacts::ArtifactManifest {
                artifact_id,
                artifact_type: "explanation".into(),
                schema_version: "1.0.0".into(),
                producer_agent: "agent".into(),
                producer_version: "1.0.0".into(),
                execution_id,
                created_at: chrono::Utc::now(),
                content_hash: "abc".into(),
                parent_artifacts: vec![],
                execution_fingerprint: None,
            },
            content: serde_json::json!({}),
        })
        .unwrap();

        svc.enqueue_knowledge_job(KnowledgeJob {
            artifact_id,
            execution_id,
            candidates: vec![candidate("acct", "bal", 9000)],
        });
        let results = svc.process_pending_jobs().unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].outcome, MergeOutcome::Inserted);

        // The fact and its citation are retrievable.
        let stored = svc
            .knowledge_repo
            .find_by_triple("ACCOUNT", "RELATES_TO", "BALANCE")
            .unwrap();
        assert_eq!(stored.len(), 1);
        let citations = svc
            .citation_repo
            .citations_for_fact(&stored[0].fact_id)
            .unwrap();
        assert_eq!(citations.len(), 1);
    }
}
