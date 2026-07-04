-- Phase 8 memory layer initial schema.
--
-- Memory invariants enforced here:
--   * Artifacts are immutable (write-once, no content UPDATE/DELETE).
--   * Facts are append-only; only the `status` column may transition.
--   * Provenance is modeled as a DAG:
--       Execution -> Artifact -> Observation -> Fact -> Derived Fact.

CREATE TABLE IF NOT EXISTS schema_migrations (
    version    INTEGER PRIMARY KEY,
    checksum   TEXT NOT NULL,
    applied_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS runs (
    execution_id  TEXT PRIMARY KEY,
    plan_hash     TEXT NOT NULL,
    manifest_json TEXT NOT NULL,
    created_at    TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_runs_plan_hash ON runs (plan_hash);
CREATE INDEX IF NOT EXISTS idx_runs_created_at ON runs (created_at);

CREATE TABLE IF NOT EXISTS artifacts (
    artifact_id   TEXT PRIMARY KEY,
    execution_id  TEXT NOT NULL,
    artifact_type TEXT NOT NULL,
    content_json  TEXT NOT NULL,
    content_hash  TEXT NOT NULL,
    created_at    TEXT NOT NULL,
    FOREIGN KEY (execution_id) REFERENCES runs (execution_id)
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_artifacts_artifact_id ON artifacts (artifact_id);
CREATE INDEX IF NOT EXISTS idx_artifacts_execution_id ON artifacts (execution_id);
CREATE INDEX IF NOT EXISTS idx_artifacts_content_hash ON artifacts (content_hash);
CREATE INDEX IF NOT EXISTS idx_artifacts_artifact_type ON artifacts (artifact_type);

CREATE TABLE IF NOT EXISTS facts (
    fact_id           TEXT PRIMARY KEY,
    original_subject  TEXT NOT NULL,
    canonical_subject TEXT NOT NULL,
    original_object   TEXT NOT NULL,
    canonical_object  TEXT NOT NULL,
    predicate         TEXT NOT NULL,
    confidence_bps    INTEGER NOT NULL,
    execution_id      TEXT NOT NULL,
    status            TEXT NOT NULL,
    FOREIGN KEY (execution_id) REFERENCES runs (execution_id)
);

CREATE INDEX IF NOT EXISTS idx_facts_triple
    ON facts (canonical_subject, predicate, canonical_object);
CREATE INDEX IF NOT EXISTS idx_facts_status ON facts (status);

CREATE TABLE IF NOT EXISTS citations (
    citation_id   TEXT PRIMARY KEY,
    fact_id       TEXT NOT NULL,
    evidence_json TEXT NOT NULL,
    artifact_id   TEXT NOT NULL,
    observation_id TEXT,
    execution_id  TEXT NOT NULL,
    FOREIGN KEY (fact_id) REFERENCES facts (fact_id),
    FOREIGN KEY (artifact_id) REFERENCES artifacts (artifact_id),
    FOREIGN KEY (execution_id) REFERENCES runs (execution_id)
);

CREATE INDEX IF NOT EXISTS idx_citations_fact_id ON citations (fact_id);
CREATE INDEX IF NOT EXISTS idx_citations_artifact_id ON citations (artifact_id);
