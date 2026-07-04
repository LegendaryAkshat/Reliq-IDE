//! SQLite-backed implementation of the memory persistence traits.
//!
//! A single connection is guarded by a `Mutex`. Because SQLite transactions are
//! connection-scoped, [`MemoryStore::transaction`] issues `BEGIN`/`COMMIT`/
//! `ROLLBACK` on that connection and any repository operations performed inside
//! the closure participate in the same transaction.
//!
//! Append-only invariants are enforced at the API surface: there is no method to
//! delete or mutate artifact/fact content. Only [`KnowledgeRepository::update_status`]
//! may transition a fact's `status` column.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use reliq_core::artifacts::{ArtifactId, ExecutionId, ImmutableArtifact};
use rusqlite::{Connection, OptionalExtension};

use crate::traits::{
    AppliedMigration, ArtifactRepository, CandidateFact, Citation, CitationRepository,
    ExecutionRepository, FactId, FactStatus, KnowledgeRepository, MemoryError, MemoryStore,
    MigrationRunner, Result, RunRecord, ScientificObservationId, VerifiedFact,
};

/// Embedded migrations, applied in ascending version order.
const MIGRATIONS: &[(u32, &str, &str)] = &[(
    1,
    "001_initial",
    include_str!("../../migrations/001_initial.sql"),
)];

/// A SQLite-backed memory store implementing all persistence traits.
#[derive(Clone)]
pub struct SqliteMemoryStore {
    conn: Arc<Mutex<Connection>>,
}

fn map_sqlite_err(context: &str, err: rusqlite::Error) -> MemoryError {
    match err {
        rusqlite::Error::QueryReturnedNoRows => MemoryError::NotFound(context.to_string()),
        rusqlite::Error::SqliteFailure(e, _)
            if e.code == rusqlite::ErrorCode::ConstraintViolation =>
        {
            MemoryError::ConstraintViolation(format!("{context}: {err}"))
        }
        other => MemoryError::StorageUnavailable(format!("{context}: {other}")),
    }
}

fn to_json<T: serde::Serialize>(value: &T) -> Result<String> {
    serde_json::to_string(value).map_err(|e| MemoryError::Serialization(e.to_string()))
}

fn from_json<T: serde::de::DeserializeOwned>(s: &str) -> Result<T> {
    serde_json::from_str(s).map_err(|e| MemoryError::Serialization(e.to_string()))
}

impl SqliteMemoryStore {
    /// Opens an in-memory store and applies all pending migrations.
    ///
    /// # Errors
    /// Returns an error if the connection cannot be opened or migrations fail.
    pub fn new_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()
            .map_err(|e| MemoryError::StorageUnavailable(e.to_string()))?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")
            .map_err(|e| MemoryError::StorageUnavailable(e.to_string()))?;
        let store = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        store.apply_pending()?;
        Ok(store)
    }

    /// Opens a file-backed store and applies all pending migrations.
    ///
    /// # Errors
    /// Returns an error if the connection cannot be opened or migrations fail.
    pub fn open(path: &str) -> Result<Self> {
        let conn =
            Connection::open(path).map_err(|e| MemoryError::StorageUnavailable(e.to_string()))?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")
            .map_err(|e| MemoryError::StorageUnavailable(e.to_string()))?;
        let store = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        store.apply_pending()?;
        Ok(store)
    }

    fn checksum(sql: &str) -> String {
        use sha2::{Digest, Sha256};
        let mut hasher = Sha256::new();
        hasher.update(sql.as_bytes());
        hex::encode(hasher.finalize())
    }
}

impl MigrationRunner for SqliteMemoryStore {
    fn apply_pending(&self) -> Result<Vec<AppliedMigration>> {
        let conn = self.conn.lock().expect("memory store mutex poisoned");
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS schema_migrations (
                version INTEGER PRIMARY KEY,
                checksum TEXT NOT NULL,
                applied_at TEXT NOT NULL
            );",
        )
        .map_err(|e| MemoryError::MigrationFailed(e.to_string()))?;

        let mut applied_versions: BTreeSet<u32> = BTreeSet::new();
        {
            let mut stmt = conn
                .prepare("SELECT version FROM schema_migrations")
                .map_err(|e| MemoryError::MigrationFailed(e.to_string()))?;
            let rows = stmt
                .query_map([], |row| row.get::<_, i64>(0))
                .map_err(|e| MemoryError::MigrationFailed(e.to_string()))?;
            for v in rows {
                applied_versions.insert(
                    u32::try_from(v.map_err(|e| MemoryError::MigrationFailed(e.to_string()))?)
                        .unwrap_or(0),
                );
            }
        }

        let mut newly_applied = Vec::new();
        for (version, _name, sql) in MIGRATIONS {
            if applied_versions.contains(version) {
                continue;
            }
            conn.execute_batch(sql)
                .map_err(|e| MemoryError::MigrationFailed(e.to_string()))?;
            let checksum = Self::checksum(sql);
            let applied_at = chrono::Utc::now().to_rfc3339();
            conn.execute(
                "INSERT INTO schema_migrations (version, checksum, applied_at) VALUES (?1, ?2, ?3)",
                rusqlite::params![i64::from(*version), checksum, applied_at],
            )
            .map_err(|e| MemoryError::MigrationFailed(e.to_string()))?;
            newly_applied.push(AppliedMigration {
                version: *version,
                checksum,
                applied_at,
            });
        }
        Ok(newly_applied)
    }

    fn current_version(&self) -> Result<Option<u32>> {
        let conn = self.conn.lock().expect("memory store mutex poisoned");
        let v: Option<i64> = conn
            .query_row("SELECT MAX(version) FROM schema_migrations", [], |row| {
                row.get(0)
            })
            .optional()
            .map_err(|e| map_sqlite_err("current_version", e))?
            .flatten();
        Ok(v.map(|x| u32::try_from(x).unwrap_or(0)))
    }
}

impl MemoryStore for SqliteMemoryStore {
    fn transaction(&self, work: &mut dyn FnMut() -> Result<()>) -> Result<()> {
        {
            let conn = self.conn.lock().expect("memory store mutex poisoned");
            conn.execute_batch("BEGIN")
                .map_err(|e| map_sqlite_err("begin", e))?;
        }
        match work() {
            Ok(()) => {
                let conn = self.conn.lock().expect("memory store mutex poisoned");
                conn.execute_batch("COMMIT")
                    .map_err(|e| map_sqlite_err("commit", e))
            }
            Err(err) => {
                let conn = self.conn.lock().expect("memory store mutex poisoned");
                let _ = conn.execute_batch("ROLLBACK");
                Err(err)
            }
        }
    }
}

impl ExecutionRepository for SqliteMemoryStore {
    fn insert_run(&self, run: &RunRecord) -> Result<()> {
        let conn = self.conn.lock().expect("memory store mutex poisoned");
        conn.execute(
            "INSERT INTO runs (execution_id, plan_hash, manifest_json, created_at)
             VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![
                run.execution_id.to_string(),
                run.plan_hash,
                run.manifest_json,
                run.created_at
            ],
        )
        .map_err(|e| map_sqlite_err("insert_run", e))?;
        Ok(())
    }

    fn get_run(&self, id: &ExecutionId) -> Result<RunRecord> {
        let conn = self.conn.lock().expect("memory store mutex poisoned");
        conn.query_row(
            "SELECT execution_id, plan_hash, manifest_json, created_at FROM runs
             WHERE execution_id = ?1",
            rusqlite::params![id.to_string()],
            |row| {
                Ok(RunRecord {
                    execution_id: *id,
                    plan_hash: row.get(1)?,
                    manifest_json: row.get(2)?,
                    created_at: row.get(3)?,
                })
            },
        )
        .map_err(|e| map_sqlite_err(&format!("get_run {id}"), e))
    }
}

impl ArtifactRepository for SqliteMemoryStore {
    fn store(&self, artifact: &ImmutableArtifact) -> Result<()> {
        let full = to_json(artifact)?;
        let conn = self.conn.lock().expect("memory store mutex poisoned");
        conn.execute(
            "INSERT INTO artifacts
                (artifact_id, execution_id, artifact_type, content_json, content_hash, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![
                artifact.manifest.artifact_id.to_string(),
                artifact.manifest.execution_id.to_string(),
                artifact.manifest.artifact_type,
                full,
                artifact.manifest.content_hash,
                artifact.manifest.created_at.to_rfc3339(),
            ],
        )
        .map_err(|e| map_sqlite_err("store artifact", e))?;
        Ok(())
    }

    fn get(&self, id: &ArtifactId) -> Result<ImmutableArtifact> {
        let conn = self.conn.lock().expect("memory store mutex poisoned");
        let json: String = conn
            .query_row(
                "SELECT content_json FROM artifacts WHERE artifact_id = ?1",
                rusqlite::params![id.to_string()],
                |row| row.get(0),
            )
            .map_err(|e| map_sqlite_err(&format!("get artifact {id}"), e))?;
        from_json(&json)
    }
}

impl KnowledgeRepository for SqliteMemoryStore {
    fn insert_fact(&self, fact: &VerifiedFact) -> Result<()> {
        let conn = self.conn.lock().expect("memory store mutex poisoned");
        conn.execute(
            "INSERT INTO facts
                (fact_id, original_subject, canonical_subject, original_object,
                 canonical_object, predicate, confidence_bps, execution_id, status)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            rusqlite::params![
                fact.fact_id.to_string(),
                fact.candidate.original_subject,
                fact.candidate.canonical_subject,
                fact.candidate.original_object,
                fact.candidate.canonical_object,
                fact.candidate.predicate,
                i64::from(fact.candidate.confidence_bps),
                fact.execution_id.to_string(),
                fact.status.as_str(),
            ],
        )
        .map_err(|e| map_sqlite_err("insert_fact", e))?;
        Ok(())
    }

    fn get_fact(&self, id: &FactId) -> Result<VerifiedFact> {
        let conn = self.conn.lock().expect("memory store mutex poisoned");
        let fact = conn
            .query_row(
                "SELECT original_subject, canonical_subject, original_object, canonical_object,
                        predicate, confidence_bps, execution_id, status
                 FROM facts WHERE fact_id = ?1",
                rusqlite::params![id.to_string()],
                |row| row_to_fact(*id, row),
            )
            .map_err(|e| map_sqlite_err(&format!("get_fact {id}"), e))?;
        hydrate_fact(&conn, fact)
    }

    fn update_status(&self, id: &FactId, status: FactStatus) -> Result<()> {
        let conn = self.conn.lock().expect("memory store mutex poisoned");
        let changed = conn
            .execute(
                "UPDATE facts SET status = ?1 WHERE fact_id = ?2",
                rusqlite::params![status.as_str(), id.to_string()],
            )
            .map_err(|e| map_sqlite_err("update_status", e))?;
        if changed == 0 {
            return Err(MemoryError::NotFound(format!("fact {id}")));
        }
        Ok(())
    }

    fn find_by_triple(
        &self,
        subject: &str,
        predicate: &str,
        object: &str,
    ) -> Result<Vec<VerifiedFact>> {
        let conn = self.conn.lock().expect("memory store mutex poisoned");
        let mut stmt = conn
            .prepare(
                "SELECT fact_id, original_subject, canonical_subject, original_object,
                        canonical_object, predicate, confidence_bps, execution_id, status
                 FROM facts
                 WHERE canonical_subject = ?1 AND predicate = ?2 AND canonical_object = ?3",
            )
            .map_err(|e| map_sqlite_err("find_by_triple", e))?;
        let rows = stmt
            .query_map(rusqlite::params![subject, predicate, object], |row| {
                let id_str: String = row.get(0)?;
                let fact_id = id_str.parse::<FactId>().map_err(|_| {
                    rusqlite::Error::InvalidColumnType(
                        0,
                        "fact_id".into(),
                        rusqlite::types::Type::Text,
                    )
                })?;
                row_to_fact_with_id(fact_id, row)
            })
            .map_err(|e| map_sqlite_err("find_by_triple", e))?;

        let mut facts = Vec::new();
        for r in rows {
            let fact = r.map_err(|e| map_sqlite_err("find_by_triple row", e))?;
            facts.push(hydrate_fact(&conn, fact)?);
        }
        Ok(facts)
    }
}

impl CitationRepository for SqliteMemoryStore {
    fn insert_citation(&self, citation: &Citation) -> Result<()> {
        let conn = self.conn.lock().expect("memory store mutex poisoned");
        conn.execute(
            "INSERT INTO citations
                (citation_id, fact_id, evidence_json, artifact_id, observation_id, execution_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![
                citation.citation_id.to_string(),
                citation.fact_id.to_string(),
                citation.evidence_json,
                citation.artifact_id.to_string(),
                citation.observation_id.map(|o| o.to_string()),
                citation.execution_id.to_string(),
            ],
        )
        .map_err(|e| map_sqlite_err("insert_citation", e))?;
        Ok(())
    }

    fn citations_for_fact(&self, fact_id: &FactId) -> Result<Vec<Citation>> {
        let conn = self.conn.lock().expect("memory store mutex poisoned");
        let mut stmt = conn
            .prepare(
                "SELECT citation_id, fact_id, evidence_json, artifact_id, observation_id, execution_id
                 FROM citations WHERE fact_id = ?1",
            )
            .map_err(|e| map_sqlite_err("citations_for_fact", e))?;
        let rows = stmt
            .query_map(rusqlite::params![fact_id.to_string()], |row| {
                row_to_citation(row)
            })
            .map_err(|e| map_sqlite_err("citations_for_fact", e))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| map_sqlite_err("citations_for_fact row", e))?);
        }
        Ok(out)
    }
}

fn parse_uuid_col<T: std::str::FromStr>(
    row: &rusqlite::Row<'_>,
    idx: usize,
) -> rusqlite::Result<T> {
    let s: String = row.get(idx)?;
    s.parse::<T>().map_err(|_| {
        rusqlite::Error::InvalidColumnType(idx, "uuid".into(), rusqlite::types::Type::Text)
    })
}

/// Builds a `VerifiedFact` from a row that starts at `original_subject` (no id
/// column selected); `id` is supplied by the caller.
fn row_to_fact(id: FactId, row: &rusqlite::Row<'_>) -> rusqlite::Result<VerifiedFact> {
    let conf: i64 = row.get(5)?;
    let exec: ExecutionId = parse_uuid_col(row, 6)?;
    let status_label: String = row.get(7)?;
    let status = FactStatus::from_label(&status_label).unwrap_or(FactStatus::Candidate);
    Ok(VerifiedFact {
        fact_id: id,
        candidate: CandidateFact {
            original_subject: row.get(0)?,
            canonical_subject: row.get(1)?,
            original_object: row.get(2)?,
            canonical_object: row.get(3)?,
            predicate: row.get(4)?,
            confidence_bps: u16::try_from(conf).unwrap_or(0),
            source_observations: Vec::new(),
        },
        status,
        citations: Vec::new(),
        execution_id: exec,
    })
}

/// Builds a `VerifiedFact` from a row that begins with `fact_id` at index 0;
/// column offsets are shifted by one.
fn row_to_fact_with_id(id: FactId, row: &rusqlite::Row<'_>) -> rusqlite::Result<VerifiedFact> {
    let conf: i64 = row.get(6)?;
    let exec: ExecutionId = parse_uuid_col(row, 7)?;
    let status_label: String = row.get(8)?;
    let status = FactStatus::from_label(&status_label).unwrap_or(FactStatus::Candidate);
    Ok(VerifiedFact {
        fact_id: id,
        candidate: CandidateFact {
            original_subject: row.get(1)?,
            canonical_subject: row.get(2)?,
            original_object: row.get(3)?,
            canonical_object: row.get(4)?,
            predicate: row.get(5)?,
            confidence_bps: u16::try_from(conf).unwrap_or(0),
            source_observations: Vec::new(),
        },
        status,
        citations: Vec::new(),
        execution_id: exec,
    })
}

fn row_to_citation(row: &rusqlite::Row<'_>) -> rusqlite::Result<Citation> {
    let obs: Option<String> = row.get(4)?;
    let observation_id = match obs {
        Some(s) => Some(s.parse::<ScientificObservationId>().map_err(|_| {
            rusqlite::Error::InvalidColumnType(
                4,
                "observation_id".into(),
                rusqlite::types::Type::Text,
            )
        })?),
        None => None,
    };
    Ok(Citation {
        citation_id: parse_uuid_col(row, 0)?,
        fact_id: parse_uuid_col(row, 1)?,
        evidence_json: row.get(2)?,
        artifact_id: parse_uuid_col(row, 3)?,
        observation_id,
        execution_id: parse_uuid_col(row, 5)?,
    })
}

/// Populates a fact's citations and derived source observations from the
/// citations table, preserving the provenance DAG.
fn hydrate_fact(conn: &Connection, mut fact: VerifiedFact) -> Result<VerifiedFact> {
    let mut stmt = conn
        .prepare(
            "SELECT citation_id, fact_id, evidence_json, artifact_id, observation_id, execution_id
             FROM citations WHERE fact_id = ?1",
        )
        .map_err(|e| map_sqlite_err("hydrate_fact", e))?;
    let rows = stmt
        .query_map(rusqlite::params![fact.fact_id.to_string()], |row| {
            row_to_citation(row)
        })
        .map_err(|e| map_sqlite_err("hydrate_fact", e))?;

    let mut citation_ids = Vec::new();
    let mut observations = BTreeSet::new();
    for r in rows {
        let citation = r.map_err(|e| map_sqlite_err("hydrate_fact row", e))?;
        citation_ids.push(citation.citation_id);
        if let Some(obs) = citation.observation_id {
            observations.insert(obs.to_string());
        }
    }
    fact.citations = citation_ids;
    fact.candidate.source_observations = observations
        .iter()
        .filter_map(|s| s.parse::<ScientificObservationId>().ok())
        .collect();
    Ok(fact)
}
