CREATE TABLE IF NOT EXISTS execution_fingerprints (
    fingerprint_id TEXT PRIMARY KEY,
    fingerprint_json TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS artifact_reuse (
    artifact_id TEXT NOT NULL,
    fingerprint_id TEXT NOT NULL,
    FOREIGN KEY (artifact_id) REFERENCES artifacts(artifact_id),
    FOREIGN KEY (fingerprint_id) REFERENCES execution_fingerprints(fingerprint_id),
    PRIMARY KEY (artifact_id, fingerprint_id)
);

CREATE INDEX IF NOT EXISTS idx_artifact_reuse_fingerprint_id ON artifact_reuse (fingerprint_id);
