use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::ids::{ChunkId, DocumentId, EmbeddingId, EntityId};
use crate::provenance::Provenance;
use crate::source::SourceType;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Document {
    pub id: DocumentId,
    pub source_type: SourceType,
    pub title: String,
    pub raw_content: String,
    pub normalized_content: String,
    pub mime_type: String,
    pub encoding: String,
    pub language: String,
    pub provenance: Provenance,
    pub metadata: Value,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocumentChunk {
    pub id: ChunkId,
    pub document_id: DocumentId,
    pub chunk_index: u32,
    pub raw_body: String,
    pub normalized_body: String,
    pub summary: Option<String>,
    pub language: String,
    pub mime_type: String,
    pub encoding: String,
    pub embedding_ref: Option<EmbeddingId>,
    pub linked_entities: Vec<EntityId>,
    pub provenance: Provenance,
    pub metadata: Value,
}

impl Document {
    pub fn new(
        source_type: SourceType,
        title: String,
        raw_content: String,
        mime_type: String,
        provenance: Provenance,
    ) -> Self {
        Self {
            id: DocumentId::new(),
            source_type,
            title,
            normalized_content: raw_content.clone(), // Default fallback, processors will overwrite
            raw_content,
            mime_type,
            encoding: "utf-8".to_string(),
            language: "en".to_string(),
            provenance,
            metadata: Value::Null,
        }
    }
}
