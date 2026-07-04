-- 002_aliases.sql
CREATE TABLE IF NOT EXISTS canonical_entities (
    id TEXT PRIMARY KEY,
    canonical_name TEXT NOT NULL UNIQUE,
    description TEXT,
    properties TEXT NOT NULL,      -- JSON map
    provenance TEXT NOT NULL       -- JSON representation of Provenance
);

CREATE TABLE IF NOT EXISTS entity_aliases (
    alias TEXT PRIMARY KEY,
    canonical_id TEXT NOT NULL,
    confidence TEXT NOT NULL,      -- JSON representation of Confidence
    is_human_override INTEGER DEFAULT 0,
    FOREIGN KEY(canonical_id) REFERENCES canonical_entities(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_entity_aliases_canonical ON entity_aliases(canonical_id);
