//! OpenAI embeddings vector store with JSON + SQLite persistence.

use std::path::{Path, PathBuf};

use reliq_cache_db::{CacheDb, index_fingerprint};
use reliq_graph::expand_query_terms;
use reliq_workspace::IndexResult;
use serde::{Deserialize, Serialize};

use crate::config::{is_embeddings_configured, load_ai_settings, rag_cache_dir};
use crate::providers;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VectorChunk {
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub metadata: serde_json::Map<String, serde_json::Value>,
}

#[derive(Debug, Clone)]
pub struct VectorSearchHit {
    pub chunk: VectorChunk,
    pub score: f32,
}

#[derive(Debug, Clone, Default)]
pub struct VectorStore {
    pub chunks: Vec<VectorChunk>,
    embeddings: Vec<Vec<f32>>,
    index_path: Option<PathBuf>,
}

pub fn default_vector_path(root: &Path) -> PathBuf {
    rag_cache_dir(root).join("vector_index.json")
}

fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    let dot: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let na: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let nb: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();
    let denom = na * nb;
    if denom < 1e-9 {
        dot / 1e-9
    } else {
        dot / denom
    }
}

impl VectorStore {
    pub fn new(chunks: Vec<VectorChunk>) -> Self {
        Self {
            chunks,
            embeddings: Vec::new(),
            index_path: None,
        }
    }

    pub fn embed_all(&mut self) -> Result<(), String> {
        if !is_embeddings_configured() {
            return Err("Embeddings not configured".to_string());
        }
        if self.chunks.is_empty() {
            self.embeddings.clear();
            return Ok(());
        }
        let settings = load_ai_settings();
        let model = settings
            .embedding_model_name()
            .unwrap_or_else(|| "text-embedding-3-small".to_string());
        let texts: Vec<String> = self
            .chunks
            .iter()
            .map(|c| c.text.chars().take(8000).collect())
            .collect();
        let mut all_vectors = Vec::new();
        for batch in texts.chunks(64) {
            let batch_vec: Vec<String> = batch.to_vec();
            all_vectors.extend(providers::embed_texts(&batch_vec)?);
        }
        self.embeddings = all_vectors;
        let _ = model;
        Ok(())
    }

    pub fn search_lexical(&self, query: &str, top_k: usize) -> Vec<VectorSearchHit> {
        if self.chunks.is_empty() {
            return vec![];
        }
        let terms = expand_query_terms(query);
        if terms.is_empty() {
            return vec![];
        }
        let query_lower = query.to_lowercase();
        let mut scored: Vec<(usize, f32)> = self
            .chunks
            .iter()
            .enumerate()
            .map(|(i, chunk)| (i, lexical_score(&terms, &query_lower, chunk)))
            .filter(|(_, s)| *s > 0.05)
            .collect();
        scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        scored
            .into_iter()
            .take(top_k)
            .map(|(i, score)| VectorSearchHit {
                chunk: self.chunks[i].clone(),
                score,
            })
            .collect()
    }

    pub fn search_semantic(
        &self,
        query: &str,
        top_k: usize,
    ) -> Result<Vec<VectorSearchHit>, String> {
        if self.chunks.is_empty() || self.embeddings.len() != self.chunks.len() {
            return Ok(vec![]);
        }
        let qvec = providers::embed_texts(&[query.chars().take(8000).collect::<String>()])?
            .into_iter()
            .next()
            .ok_or_else(|| "missing query embedding".to_string())?;

        let mut scored: Vec<(usize, f32)> = self
            .embeddings
            .iter()
            .enumerate()
            .map(|(i, emb)| (i, cosine_similarity(emb, &qvec)))
            .collect();
        scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        Ok(scored
            .into_iter()
            .take(top_k)
            .filter(|(_, s)| *s > 0.1)
            .map(|(i, score)| VectorSearchHit {
                chunk: self.chunks[i].clone(),
                score,
            })
            .collect())
    }

    /// Semantic search when embeddings are configured; lexical fallback on cached chunks otherwise.
    pub fn search(&self, query: &str, top_k: usize) -> Result<Vec<VectorSearchHit>, String> {
        self.search_with_options(query, top_k, true)
    }

    pub fn search_with_options(
        &self,
        query: &str,
        top_k: usize,
        allow_semantic: bool,
    ) -> Result<Vec<VectorSearchHit>, String> {
        if self.chunks.is_empty() {
            return Ok(vec![]);
        }
        if allow_semantic
            && is_embeddings_configured()
            && self.embeddings.len() == self.chunks.len()
            && self.embeddings.iter().any(|e| !e.is_empty())
        {
            return self.search_semantic(query, top_k);
        }
        Ok(self.search_lexical(query, top_k))
    }

    pub fn has_chunks(&self) -> bool {
        !self.chunks.is_empty()
    }

    pub fn has_semantic_embeddings(&self) -> bool {
        !self.chunks.is_empty()
            && self.embeddings.len() == self.chunks.len()
            && self.embeddings.iter().any(|e| !e.is_empty())
    }

    fn persist(
        &mut self,
        path: &Path,
        root: Option<&Path>,
        index: Option<&IndexResult>,
        model: &str,
    ) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let payload = serde_json::json!({
            "chunks": self.chunks,
            "embeddings": self.embeddings,
        });
        std::fs::write(path, serde_json::to_string(&payload).unwrap())
            .map_err(|e| e.to_string())?;
        self.index_path = Some(path.to_path_buf());
        if let (Some(root), Some(index)) = (root, index) {
            let db = CacheDb::new(root);
            let fp = index_fingerprint(index, None);
            let chunks_json: Vec<serde_json::Value> = self
                .chunks
                .iter()
                .map(|c| serde_json::to_value(c).unwrap())
                .collect();
            db.save_vector_index(&chunks_json, &self.embeddings, model, &fp);
        }
        Ok(())
    }

    pub fn save_lexical(
        &mut self,
        path: &Path,
        root: Option<&Path>,
        index: Option<&IndexResult>,
    ) -> Result<(), String> {
        self.embeddings.clear();
        self.persist(path, root, index, "lexical")
    }

    pub fn save_semantic(
        &mut self,
        path: &Path,
        root: Option<&Path>,
        index: Option<&IndexResult>,
    ) -> Result<(), String> {
        let model = load_ai_settings()
            .embedding_model_name()
            .unwrap_or_else(|| "text-embedding-3-small".to_string());
        self.persist(path, root, index, &model)
    }

    pub fn save(
        &mut self,
        path: &Path,
        root: Option<&Path>,
        index: Option<&IndexResult>,
    ) -> Result<(), String> {
        if self.has_semantic_embeddings() {
            self.save_semantic(path, root, index)
        } else {
            self.save_lexical(path, root, index)
        }
    }

    pub fn load(path: &Path) -> Self {
        if !path.is_file() {
            return Self::default();
        }
        let Ok(content) = std::fs::read_to_string(path) else {
            return Self::default();
        };
        let Ok(data) = serde_json::from_str::<serde_json::Value>(&content) else {
            return Self::default();
        };
        let chunks: Vec<VectorChunk> = data["chunks"]
            .as_array()
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| serde_json::from_value(v.clone()).ok())
                    .collect()
            })
            .unwrap_or_default();
        let embeddings: Vec<Vec<f32>> = data["embeddings"]
            .as_array()
            .map(|arr| {
                arr.iter()
                    .filter_map(|row| {
                        row.as_array().map(|cells| {
                            cells
                                .iter()
                                .filter_map(|v| v.as_f64().map(|f| f as f32))
                                .collect()
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        Self {
            chunks,
            embeddings,
            index_path: Some(path.to_path_buf()),
        }
    }

    pub fn load_cached(root: &Path, index: Option<&IndexResult>) -> Self {
        let db = CacheDb::new(root);
        let fp = index.as_ref().map(|i| index_fingerprint(i, None));
        if let Some(loaded) = db.load_vector_index(fp.as_deref()) {
            let (chunks_data, embeddings, _model) = loaded;
            let chunks: Vec<VectorChunk> = chunks_data
                .iter()
                .filter_map(|v| serde_json::from_value(v.clone()).ok())
                .collect();
            return Self {
                chunks,
                embeddings,
                index_path: Some(default_vector_path(root)),
            };
        }
        let json_path = default_vector_path(root);
        if json_path.is_file() {
            let mut store = Self::load(&json_path);
            if !store.chunks.is_empty()
                && let Some(idx) = index
            {
                let _ = store.save(&json_path, Some(root), Some(idx));
            }
            return store;
        }
        Self::default()
    }
}

pub fn load_vector_store(root: &Path, index: Option<&IndexResult>) -> VectorStore {
    VectorStore::load_cached(root, index)
}

fn lexical_score(terms: &[String], query_lower: &str, chunk: &VectorChunk) -> f32 {
    let hay = chunk.text.to_lowercase();
    let name = chunk
        .metadata
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_lowercase();
    let mut matched = 0usize;
    let mut tf_sum = 0f32;
    for term in terms {
        if term.len() < 2 {
            continue;
        }
        if hay.contains(term.as_str()) {
            matched += 1;
            let count = hay.matches(term.as_str()).count() as f32;
            tf_sum += count / (1.0 + hay.len() as f32 / 1000.0);
        }
        if name.contains(term.as_str()) {
            matched += 1;
            tf_sum += 0.5;
        }
    }
    if matched == 0 {
        return 0.0;
    }
    let coverage = matched as f32 / terms.len().max(1) as f32;
    let name_boost = if !name.is_empty() && query_lower.contains(name.as_str()) {
        0.35
    } else {
        0.0
    };
    (coverage * 0.55 + tf_sum.min(1.0) * 0.35 + name_boost).min(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use reliq_workspace::IndexResult;
    use std::collections::HashMap;

    #[test]
    fn load_cached_returns_chunks_without_embeddings() {
        let root = std::env::temp_dir().join(format!("reliq_load_test_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&root);
        let mut store = VectorStore::new(vec![VectorChunk {
            id: "x".into(),
            text: "interest calculation".into(),
            metadata: serde_json::Map::new(),
        }]);
        let index = IndexResult {
            root: root.to_string_lossy().to_string(),
            files: vec![],
            by_extension: HashMap::new(),
            scan_seconds: 0.0,
            skipped_dirs: 0,
        };
        store
            .save_lexical(&default_vector_path(&root), Some(&root), Some(&index))
            .expect("save");
        let loaded = VectorStore::load_cached(&root, Some(&index));
        assert!(loaded.has_chunks());
        assert!(!loaded.has_semantic_embeddings());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn search_lexical_finds_interest_chunk() {
        let store = VectorStore::new(vec![VectorChunk {
            id: "program:CBINT01C".into(),
            text: "COMPUTE WS-INTEREST = WS-BALANCE * WS-RATE".into(),
            metadata: serde_json::json!({"name": "CBINT01C", "kind": "program"})
                .as_object()
                .cloned()
                .unwrap_or_default(),
        }]);
        let hits = store.search_lexical("interest calculation", 5);
        assert!(!hits.is_empty(), "expected lexical hit");
        assert!(hits[0].chunk.text.contains("INTEREST"));
    }
}
