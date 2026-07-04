use sha2::{Digest, Sha256};
use reliq_knowledge::{Document, DocumentChunk, ChunkId, Provenance};

/// Hashing utility to compute SHA-256 for a text slice
fn compute_sha256(text: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(text.as_bytes());
    let hash = hasher.finalize();
    hash.iter().map(|b| format!("{:02x}", b)).collect()
}

/// Split document normalized text into sliding window chunks based on word count.
pub fn chunk_document(
    doc: &Document,
    chunk_size_words: usize,
    overlap_words: usize,
) -> Vec<DocumentChunk> {
    if chunk_size_words == 0 {
        return Vec::new();
    }

    let words: Vec<&str> = doc.normalized_content.split_whitespace().collect();
    if words.is_empty() {
        return Vec::new();
    }

    let mut chunks = Vec::new();
    let mut start = 0;
    let step = if chunk_size_words > overlap_words {
        chunk_size_words - overlap_words
    } else {
        1
    };

    let mut index = 0;
    while start < words.len() {
        let end = (start + chunk_size_words).min(words.len());
        let chunk_words = &words[start..end];
        let chunk_text = chunk_words.join(" ");

        let mut provenance = doc.provenance.clone();
        provenance.checksum = compute_sha256(&chunk_text);

        let chunk = DocumentChunk {
            id: ChunkId::new(),
            document_id: doc.id,
            chunk_index: index,
            raw_body: chunk_text.clone(),       // In raw document formats, this would hold the unnormalized chunk
            normalized_body: chunk_text,
            summary: None,
            language: doc.language.clone(),
            mime_type: doc.mime_type.clone(),
            encoding: doc.encoding.clone(),
            embedding_ref: None,
            linked_entities: Vec::new(),
            provenance,
            metadata: serde_json::Value::Null,
        };

        chunks.push(chunk);
        index += 1;

        if end == words.len() {
            break;
        }
        start += step;
    }

    chunks
}

#[cfg(test)]
mod tests {
    use super::*;
    use reliq_knowledge::SourceType;

    #[test]
    fn test_chunking_sliding_window() {
        let prov = Provenance::new_system("test", "fs", "test.txt", "123", "manual");
        let doc = Document {
            id: reliq_knowledge::ids::DocumentId::new(),
            source_type: SourceType::Markdown,
            title: "Test Title".to_string(),
            raw_content: "one two three four five six seven eight nine ten".to_string(),
            normalized_content: "one two three four five six seven eight nine ten".to_string(),
            mime_type: "text/markdown".to_string(),
            encoding: "utf-8".to_string(),
            language: "en".to_string(),
            provenance: prov,
            metadata: serde_json::Value::Null,
        };

        // Size 5, Overlap 2
        let chunks = chunk_document(&doc, 5, 2);
        assert!(!chunks.is_empty());
        assert_eq!(chunks[0].raw_body, "one two three four five");
        assert_eq!(chunks[1].raw_body, "four five six seven eight");
        assert_eq!(chunks[2].raw_body, "seven eight nine ten");
        assert_eq!(chunks.len(), 3);
    }
}
