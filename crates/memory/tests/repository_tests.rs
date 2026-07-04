//! Backend-agnostic repository contract test suite.
//!
//! Any store implementing the memory persistence traits must pass these tests.
//! SQLite is the first implementor; future backends (Postgres, cloud) reuse the
//! exact same suite by calling [`run_repository_contract`].

use chrono::Utc;
use reliq_core::artifacts::{ArtifactId, ArtifactManifest, ExecutionId, ImmutableArtifact};
use reliq_memory::store::SqliteMemoryStore;
use reliq_memory::traits::{
    ArtifactRepository, CandidateFact, Citation, CitationId, CitationRepository,
    ExecutionRepository, FactId, FactStatus, KnowledgeRepository, MemoryError, MemoryStore,
    MigrationRunner, RunRecord, ScientificObservationId, VerifiedFact,
};

/// A store that satisfies the full memory persistence contract.
trait ContractStore:
    ExecutionRepository
    + ArtifactRepository
    + KnowledgeRepository
    + CitationRepository
    + MemoryStore
    + MigrationRunner
{
}

impl<T> ContractStore for T where
    T: ExecutionRepository
        + ArtifactRepository
        + KnowledgeRepository
        + CitationRepository
        + MemoryStore
        + MigrationRunner
{
}

fn make_run(id: ExecutionId) -> RunRecord {
    RunRecord {
        execution_id: id,
        plan_hash: "hash123".to_string(),
        manifest_json: "{}".to_string(),
        created_at: Utc::now().to_rfc3339(),
        execution_fingerprints: vec![],
    }
}

fn make_artifact(id: ArtifactId, execution_id: ExecutionId) -> ImmutableArtifact {
    ImmutableArtifact {
        manifest: ArtifactManifest {
            artifact_id: id,
            artifact_type: "explanation".to_string(),
            schema_version: "1.0.0".to_string(),
            producer_agent: "agent".to_string(),
            producer_version: "1.0.0".to_string(),
            execution_id,
            created_at: Utc::now(),
            content_hash: "abc123".to_string(),
            parent_artifacts: vec![],
            execution_fingerprint: None,
        },
        content: serde_json::json!({ "summary": "hello" }),
    }
}

fn make_fact(execution_id: ExecutionId, conf: u16) -> VerifiedFact {
    VerifiedFact {
        fact_id: FactId::new(),
        candidate: CandidateFact {
            original_subject: "acct".into(),
            canonical_subject: "ACCOUNT".into(),
            original_object: "bal".into(),
            canonical_object: "BALANCE".into(),
            predicate: "HAS".into(),
            confidence_bps: conf,
            source_observations: vec![],
        },
        status: FactStatus::Verified,
        citations: vec![],
        execution_id,
    }
}

fn run_repository_contract<S: ContractStore>(store: &S) {
    // --- Migration version tracking ---------------------------------------
    let version = store.current_version().expect("current_version");
    assert_eq!(version, Some(2), "initial migration should be applied");
    // Re-applying is idempotent (no new migrations).
    let reapplied = store.apply_pending().expect("apply_pending idempotent");
    assert!(reapplied.is_empty(), "no migrations should be pending");

    // --- Run + artifact round-trip ----------------------------------------
    let execution_id = ExecutionId::new();
    store
        .insert_run(&make_run(execution_id))
        .expect("insert_run");

    let artifact_id = ArtifactId::new();
    let artifact = make_artifact(artifact_id, execution_id);
    store.store(&artifact).expect("store artifact");

    let loaded = store.get(&artifact_id).expect("get artifact");
    assert_eq!(loaded.manifest.artifact_id, artifact_id);
    assert_eq!(loaded.content["summary"], "hello");

    // Missing artifact yields NotFound.
    let missing = store.get(&ArtifactId::new());
    assert!(matches!(missing, Err(MemoryError::NotFound(_))));

    // Duplicate run insert is a constraint violation (append-only identity).
    let dup = store.insert_run(&make_run(execution_id));
    assert!(matches!(dup, Err(MemoryError::ConstraintViolation(_))));

    // --- Fact insert, lookup, status transitions --------------------------
    let fact = make_fact(execution_id, 8000);
    let fact_id = fact.fact_id;
    store.insert_fact(&fact).expect("insert_fact");

    let found = store
        .find_by_triple("ACCOUNT", "HAS", "BALANCE")
        .expect("find_by_triple");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].fact_id, fact_id);
    assert_eq!(found[0].status, FactStatus::Verified);

    // Status transition Verified -> Superseded (content untouched).
    store
        .update_status(&fact_id, FactStatus::Superseded)
        .expect("update_status");
    let after = store.get_fact(&fact_id).expect("get_fact");
    assert_eq!(after.status, FactStatus::Superseded);
    assert_eq!(after.candidate.confidence_bps, 8000, "content is immutable");

    // Updating a nonexistent fact yields NotFound.
    let bad = store.update_status(&FactId::new(), FactStatus::Deprecated);
    assert!(matches!(bad, Err(MemoryError::NotFound(_))));

    // --- Provenance / citation preservation -------------------------------
    let observation_id = ScientificObservationId::new();
    let citation = Citation {
        citation_id: CitationId::new(),
        fact_id,
        evidence_json: "{\"k\":1}".to_string(),
        artifact_id,
        observation_id: Some(observation_id),
        execution_id,
    };
    store.insert_citation(&citation).expect("insert_citation");

    let citations = store
        .citations_for_fact(&fact_id)
        .expect("citations_for_fact");
    assert_eq!(citations.len(), 1);
    assert_eq!(citations[0].artifact_id, artifact_id);
    assert_eq!(citations[0].observation_id, Some(observation_id));

    // Hydration re-derives provenance (citations + source observations).
    let hydrated = store.get_fact(&fact_id).expect("get_fact hydrated");
    assert_eq!(hydrated.citations.len(), 1);
    assert!(
        hydrated
            .candidate
            .source_observations
            .contains(&observation_id)
    );
}

fn run_transaction_rollback_contract<S: ContractStore>(store: &S) {
    let execution_id = ExecutionId::new();
    store
        .insert_run(&make_run(execution_id))
        .expect("insert_run");

    // A transaction that fails must leave no partial writes.
    let fact = make_fact(execution_id, 9000);
    let fact_id = fact.fact_id;
    let result = store.transaction(&mut || {
        store.insert_fact(&fact)?;
        // Force a failure mid-transaction.
        Err(MemoryError::ConstraintViolation("forced".into()))
    });
    assert!(result.is_err());

    // The fact must not exist after rollback.
    let after = store.get_fact(&fact_id);
    assert!(matches!(after, Err(MemoryError::NotFound(_))));

    // A committing transaction persists all writes.
    let ok_fact = make_fact(execution_id, 9100);
    let ok_id = ok_fact.fact_id;
    store
        .transaction(&mut || {
            store.insert_fact(&ok_fact)?;
            Ok(())
        })
        .expect("commit");
    assert!(store.get_fact(&ok_id).is_ok());
}

#[test]
fn sqlite_passes_repository_contract() {
    let store = SqliteMemoryStore::new_in_memory().expect("in-memory store");
    run_repository_contract(&store);
}

#[test]
fn sqlite_passes_transaction_contract() {
    let store = SqliteMemoryStore::new_in_memory().expect("in-memory store");
    run_transaction_rollback_contract(&store);
}
