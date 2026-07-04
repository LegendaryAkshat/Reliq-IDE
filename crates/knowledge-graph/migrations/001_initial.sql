-- 001_initial.sql
CREATE TABLE IF NOT EXISTS graph_nodes (
    id TEXT PRIMARY KEY,
    labels TEXT NOT NULL,          -- JSON array of strings
    properties TEXT NOT NULL,      -- JSON map
    provenance TEXT NOT NULL,      -- JSON representation of Provenance
    version INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS graph_edges (
    id TEXT PRIMARY KEY,
    source TEXT NOT NULL,
    target TEXT NOT NULL,
    edge_type TEXT NOT NULL,
    properties TEXT NOT NULL,      -- JSON map
    confidence TEXT NOT NULL,      -- JSON representation of Confidence
    provenance TEXT NOT NULL,      -- JSON representation of Provenance
    FOREIGN KEY(source) REFERENCES graph_nodes(id) ON DELETE CASCADE,
    FOREIGN KEY(target) REFERENCES graph_nodes(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_graph_edges_source ON graph_edges(source);
CREATE INDEX IF NOT EXISTS idx_graph_edges_target ON graph_edges(target);
CREATE INDEX IF NOT EXISTS idx_graph_edges_type ON graph_edges(edge_type);
