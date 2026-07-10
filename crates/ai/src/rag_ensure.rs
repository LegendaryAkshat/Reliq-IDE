//! Per-project vector RAG ensure — build when missing or stale.

use std::collections::HashSet;
use std::path::Path;
use std::sync::{Mutex, OnceLock};

use reliq_cache_db::{CacheDb, index_fingerprint};
use reliq_workspace::{EstateSnapshot, IndexResult};

use crate::config::is_embeddings_configured;
use crate::index_builder::{build_lexical_index, embed_index};
use crate::vector_store::{VectorStore, default_vector_path, load_vector_store};

fn building_set() -> &'static Mutex<HashSet<String>> {
    static SET: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
    SET.get_or_init(|| Mutex::new(HashSet::new()))
}

pub fn is_rag_building(project_key: &str) -> bool {
    building_set()
        .lock()
        .map(|g| g.contains(project_key))
        .unwrap_or(false)
}

pub fn vector_index_built(root: &Path) -> bool {
    default_vector_path(root).is_file()
}

pub fn lexical_index_built(root: &Path, index: &IndexResult) -> bool {
    let fp = index_fingerprint(index, None);
    let db = CacheDb::new(root);
    if let Some((chunks, _, _)) = db.load_vector_index(Some(&fp)) {
        return !chunks.is_empty();
    }
    if vector_index_built(root) {
        let vs = VectorStore::load(&default_vector_path(root));
        return vs.has_chunks();
    }
    false
}

pub fn semantic_index_built(root: &Path, index: &IndexResult) -> bool {
    let fp = index_fingerprint(index, None);
    let db = CacheDb::new(root);
    if let Some((chunks, emb, model)) = db.load_vector_index(Some(&fp)) {
        return model != "lexical"
            && emb.len() == chunks.len()
            && emb.iter().any(|e| !e.is_empty());
    }
    load_vector_store(root, Some(index)).has_semantic_embeddings()
}

pub fn vector_index_stale(root: &Path, index: &IndexResult) -> bool {
    if !vector_index_built(root) {
        return true;
    }
    let fp = index_fingerprint(index, None);
    let db = CacheDb::new(root);
    if db.load_vector_index(Some(&fp)).is_some() {
        return false;
    }
    true
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct EnsureRagResult {
    pub status: String,
    pub vector_index_built: bool,
    pub lexical_index_built: bool,
    pub semantic_index_built: bool,
    pub reason: String,
}

struct BuildingGuard {
    project_key: String,
}

impl Drop for BuildingGuard {
    fn drop(&mut self) {
        if let Ok(mut g) = building_set().lock() {
            g.remove(&self.project_key);
        }
    }
}

pub fn ensure_rag_index(
    project_key: &str,
    store: &EstateSnapshot,
    root: &Path,
    index: &IndexResult,
    force: bool,
) -> EnsureRagResult {
    if is_rag_building(project_key) {
        return EnsureRagResult {
            status: "building".into(),
            vector_index_built: lexical_index_built(root, index),
            lexical_index_built: lexical_index_built(root, index),
            semantic_index_built: semantic_index_built(root, index),
            reason: "Vector index build in progress".into(),
        };
    }

    let lexical_ok = lexical_index_built(root, index) && !vector_index_stale(root, index);
    let semantic_needed = is_embeddings_configured();
    let semantic_ok = !semantic_needed || semantic_index_built(root, index);

    if !force && lexical_ok && semantic_ok {
        return EnsureRagResult {
            status: "ready".into(),
            vector_index_built: true,
            lexical_index_built: true,
            semantic_index_built: semantic_ok,
            reason: "Vector index up to date".into(),
        };
    }

    let pk = project_key.to_string();
    let store_clone = store.clone();
    let root_buf = root.to_path_buf();
    let index_clone = index.clone();
    let need_lexical = force || !lexical_ok || vector_index_stale(root, index);
    let need_semantic = semantic_needed && (force || !semantic_ok);

    if let Ok(mut g) = building_set().lock() {
        g.insert(pk.clone());
    }

    std::thread::spawn(move || {
        let _guard = BuildingGuard { project_key: pk };
        if need_lexical {
            let _ = build_lexical_index(&store_clone, &root_buf, &index_clone);
        }
        if need_semantic {
            let _ = embed_index(&root_buf, &index_clone);
        }
    });

    let reason = if need_lexical && need_semantic {
        "Building lexical index and semantic embeddings in background".into()
    } else if need_lexical {
        "Building lexical index in background".into()
    } else {
        "Upgrading lexical index with semantic embeddings".into()
    };

    EnsureRagResult {
        status: "building".into(),
        vector_index_built: lexical_index_built(root, index),
        lexical_index_built: lexical_index_built(root, index),
        semantic_index_built: semantic_index_built(root, index),
        reason,
    }
}

pub fn rag_status_for_project(
    project_key: &str,
    root: &Path,
    graph_ready: bool,
    index: Option<&IndexResult>,
) -> serde_json::Value {
    let building = is_rag_building(project_key);
    let lexical = index
        .map(|i| lexical_index_built(root, i))
        .unwrap_or_else(|| vector_index_built(root));
    let semantic = index
        .map(|i| semantic_index_built(root, i))
        .unwrap_or(false);
    serde_json::json!({
        "vector_index_built": lexical && !building,
        "lexical_index_built": lexical && !building,
        "semantic_index_built": semantic && !building,
        "building": building,
        "embeddings_available": is_embeddings_configured(),
        "graph_ready": graph_ready,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use reliq_workspace::IndexResult;
    use std::collections::HashMap;

    #[test]
    fn vector_index_stale_true_on_fingerprint_mismatch() {
        let root = std::env::temp_dir().join(format!("reliq_stale_test_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&root);
        let index = IndexResult {
            root: root.to_string_lossy().to_string(),
            files: vec![],
            by_extension: HashMap::new(),
            scan_seconds: 0.0,
            skipped_dirs: 0,
        };
        let store = EstateSnapshot::empty(&root);
        let _ = crate::index_builder::build_lexical_index(&store, &root, &index);
        assert!(!vector_index_stale(&root, &index));

        let mut stale_index = index.clone();
        stale_index.files.push(reliq_workspace::FileEntry {
            name: "new.cbl".into(),
            relative_path: "new.cbl".into(),
            extension: "cbl".into(),
            size_bytes: 1,
            modified_ts: 0.0,
        });
        assert!(vector_index_stale(&root, &stale_index));
        let _ = std::fs::remove_dir_all(&root);
    }
}
