-- 003_documents.sql
CREATE TABLE IF NOT EXISTS documents (
    id TEXT PRIMARY KEY,
    source_type TEXT NOT NULL,
    title TEXT NOT NULL,
    raw_content TEXT NOT NULL,
    normalized_content TEXT NOT NULL,
    mime_type TEXT NOT NULL,
    encoding TEXT NOT NULL,
    language TEXT NOT NULL,
    provenance TEXT NOT NULL,      -- JSON representation of Provenance
    metadata_json TEXT NOT NULL    -- JSON representation of Metadata
);

CREATE TABLE IF NOT EXISTS document_chunks (
    id TEXT PRIMARY KEY,
    document_id TEXT NOT NULL,
    chunk_index INTEGER NOT NULL,
    raw_body TEXT NOT NULL,
    normalized_body TEXT NOT NULL,
    summary TEXT,
    language TEXT NOT NULL,
    mime_type TEXT NOT NULL,
    encoding TEXT NOT NULL,
    embedding_ref TEXT,            -- Optional UUID String
    provenance TEXT NOT NULL,      -- JSON representation of Provenance
    metadata_json TEXT NOT NULL,   -- JSON representation of Metadata
    FOREIGN KEY(document_id) REFERENCES documents(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS entity_chunk_links (
    entity_id TEXT NOT NULL,
    chunk_id TEXT NOT NULL,
    PRIMARY KEY(entity_id, chunk_id),
    FOREIGN KEY(chunk_id) REFERENCES document_chunks(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_document_chunks_doc ON document_chunks(document_id);
CREATE INDEX IF NOT EXISTS idx_entity_chunk_links_chunk ON entity_chunk_links(chunk_id);
