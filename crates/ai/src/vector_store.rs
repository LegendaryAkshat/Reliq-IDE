//! OpenAI embeddings vector store with JSON + SQLite persistence.

use std::path::{Path, PathBuf};

use reliq_cache_db::{index_fingerprint, CacheDb};
use reliq_workspace::IndexResult;
use serde::{Deserialize, Serialize};

use crate::config::{get_openai_api_key, rag_cache_dir, EMBEDDING_MODEL};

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
    if denom < 1e-9 { dot / 1e-9 } else { dot / denom }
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
        let key = get_openai_api_key().ok_or_else(|| "OPENAI_KEY not set".to_string())?;
        if self.chunks.is_empty() {
            self.embeddings.clear();
            return Ok(());
        }
        let client = reqwest::blocking::Client::new();
        let mut all_vectors = Vec::new();
        let texts: Vec<String> = self
            .chunks
            .iter()
            .map(|c| c.text.chars().take(8000).collect())
            .collect();
        for batch in texts.chunks(64) {
            let body = serde_json::json!({
                "model": EMBEDDING_MODEL,
                "input": batch,
            });
            let resp: serde_json::Value = client
                .post("https://api.openai.com/v1/embeddings")
                .bearer_auth(&key)
                .json(&body)
                .send()
                .map_err(|e| e.to_string())?
                .json()
                .map_err(|e| e.to_string())?;
            let data = resp["data"]
                .as_array()
                .ok_or_else(|| "invalid embedding response".to_string())?;
            for item in data {
                let emb: Vec<f32> = item["embedding"]
                    .as_array()
                    .ok_or_else(|| "missing embedding".to_string())?
                    .iter()
                    .filter_map(|v| v.as_f64().map(|f| f as f32))
                    .collect();
                all_vectors.push(emb);
            }
        }
        self.embeddings = all_vectors;
        Ok(())
    }

    pub fn search(&self, query: &str, top_k: usize) -> Result<Vec<VectorSearchHit>, String> {
        if self.chunks.is_empty() || self.embeddings.len() != self.chunks.len() {
            return Ok(vec![]);
        }
        let key = get_openai_api_key().ok_or_else(|| "OPENAI_KEY not set".to_string())?;
        let client = reqwest::blocking::Client::new();
        let body = serde_json::json!({
            "model": EMBEDDING_MODEL,
            "input": [query.chars().take(8000).collect::<String>()],
        });
        let resp: serde_json::Value = client
            .post("https://api.openai.com/v1/embeddings")
            .bearer_auth(&key)
            .json(&body)
            .send()
            .map_err(|e| e.to_string())?
            .json()
            .map_err(|e| e.to_string())?;
        let qvec: Vec<f32> = resp["data"][0]["embedding"]
            .as_array()
            .ok_or_else(|| "missing query embedding".to_string())?
            .iter()
            .filter_map(|v| v.as_f64().map(|f| f as f32))
            .collect();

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

    pub fn save(&mut self, path: &Path, root: Option<&Path>, index: Option<&IndexResult>) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let payload = serde_json::json!({
            "chunks": self.chunks,
            "embeddings": self.embeddings,
        });
        std::fs::write(path, serde_json::to_string(&payload).unwrap()).map_err(|e| e.to_string())?;
        self.index_path = Some(path.to_path_buf());
        if let (Some(root), Some(index)) = (root, index) {
            let db = CacheDb::new(root);
            let fp = index_fingerprint(index, None);
            let chunks_json: Vec<serde_json::Value> =
                self.chunks.iter().map(|c| serde_json::to_value(c).unwrap()).collect();
            db.save_vector_index(&chunks_json, &self.embeddings, EMBEDDING_MODEL, &fp);
        }
        Ok(())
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
            if !store.chunks.is_empty() && !store.embeddings.is_empty() {
                if let Some(idx) = index {
                    let _ = store.save(&json_path, Some(root), Some(idx));
                }
            }
            return store;
        }
        Self::default()
    }
}

pub fn load_vector_store(root: &Path, index: Option<&IndexResult>) -> VectorStore {
    VectorStore::load_cached(root, index)
}
