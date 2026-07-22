//! Build vector index from knowledge base + source snippets.

use std::path::Path;

use reliq_workspace::{EstateQueryEngine, EstateSnapshot, IndexResult, dependents_of};

use crate::config::is_embeddings_configured;
use crate::vector_store::{VectorChunk, VectorStore, default_vector_path, load_vector_store};

fn chunk_from_entity(ent: &reliq_workspace::EstateEntity, store: &EstateSnapshot) -> VectorChunk {
    let deps = dependents_of(store, &ent.id);
    let dep_summary: Vec<String> = deps
        .iter()
        .take(8)
        .map(|d| {
            let name = store
                .entities
                .get(&d.from_id)
                .map(|e| e.name.as_str())
                .unwrap_or(&d.from_id);
            format!("{}->{}", d.rel_type, name)
        })
        .collect();
    let text = format!(
        "Entity [{}] {}. Sources: {}. Properties: {:?}. Used by: {}.",
        ent.kind,
        ent.name,
        ent.source_files
            .iter()
            .take(3)
            .cloned()
            .collect::<Vec<_>>()
            .join(", "),
        ent.properties,
        if dep_summary.is_empty() {
            "none recorded".to_string()
        } else {
            dep_summary.join(", ")
        }
    );
    let mut metadata = serde_json::Map::new();
    metadata.insert("kind".into(), serde_json::json!(ent.kind));
    metadata.insert("name".into(), serde_json::json!(ent.name));
    metadata.insert("type".into(), serde_json::json!("entity"));
    VectorChunk {
        id: ent.id.clone(),
        text,
        metadata,
    }
}

fn chunks_from_files(root: &Path, index: &IndexResult, limit: usize) -> Vec<VectorChunk> {
    let mut chunks = Vec::new();
    let priority_ext = [
        "cbl", "cob", "sqb", "cpy", "copy", "jcl", "prc", "proc", "sql", "bms", "dbd", "psb", "csd",
    ];
    const LINES_PER_CHUNK: usize = 120;
    let mut files_seen = 0usize;
    for ext in priority_ext {
        for entry in index.by_extension.get(ext).into_iter().flatten() {
            if files_seen >= limit {
                return chunks;
            }
            let path = root.join(&entry.relative_path);
            if !path.is_file() {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            if text.chars().take(5).any(|c| c == '\0') {
                continue;
            }
            files_seen += 1;
            let lines: Vec<&str> = text.lines().collect();
            if lines.is_empty() {
                continue;
            }
            let mut part = 0usize;
            for start in (0..lines.len()).step_by(LINES_PER_CHUNK) {
                let end = (start + LINES_PER_CHUNK).min(lines.len());
                let body = lines[start..end].join("\n");
                let mut metadata = serde_json::Map::new();
                metadata.insert("path".into(), serde_json::json!(entry.relative_path));
                metadata.insert("extension".into(), serde_json::json!(ext));
                metadata.insert("type".into(), serde_json::json!("source"));
                metadata.insert("line_start".into(), serde_json::json!(start + 1));
                metadata.insert("line_end".into(), serde_json::json!(end));
                chunks.push(VectorChunk {
                    id: format!("file:{}#{}", entry.relative_path, part),
                    text: format!(
                        "Source file {} ({ext}) lines {}-{}:\n{}",
                        path.file_name().unwrap_or_default().to_string_lossy(),
                        start + 1,
                        end,
                        body.chars().take(8000).collect::<String>()
                    ),
                    metadata,
                });
                part += 1;
                if part >= 40 {
                    break;
                }
            }
        }
    }
    chunks
}

pub fn collect_rag_chunks(
    store: &EstateSnapshot,
    root: &Path,
    index: &IndexResult,
) -> Vec<VectorChunk> {
    let qe = EstateQueryEngine::new(store);
    let mut chunks = Vec::new();
    let inv = qe.inventory_summary();
    let mut summary_meta = serde_json::Map::new();
    summary_meta.insert("type".into(), serde_json::json!("summary"));
    chunks.push(VectorChunk {
        id: "estate:summary".into(),
        text: format!(
            "Estate summary for {:?}. Total lines: {}. Programs: {}. Copybooks: {}. Tables: {}. CICS screens: {}. Entry points: {}. Dependencies: {}.",
            root,
            inv.get("total_lines").and_then(|v| v.as_u64()).unwrap_or(0),
            inv.get("programs").and_then(|v| v.as_u64()).unwrap_or(0),
            inv.get("copybooks").and_then(|v| v.as_u64()).unwrap_or(0),
            inv.get("tables").and_then(|v| v.as_u64()).unwrap_or(0),
            inv.get("cics_screens").and_then(|v| v.as_u64()).unwrap_or(0),
            inv.get("entry_points").and_then(|v| v.as_u64()).unwrap_or(0),
            inv.get("total_dependencies").and_then(|v| v.as_u64()).unwrap_or(0),
        ),
        metadata: summary_meta,
    });

    for ent in store.entities.values() {
        chunks.push(chunk_from_entity(ent, store));
    }
    chunks.extend(chunks_from_files(
        root,
        index,
        reliq_config::hardware_limits()
            .max_regex_files
            .saturating_mul(20)
            .max(500),
    ));
    chunks
}

/// Build lexical chunk index (no embeddings required).
pub fn build_lexical_index(
    store: &EstateSnapshot,
    root: &Path,
    index: &IndexResult,
) -> Result<VectorStore, String> {
    let chunks = collect_rag_chunks(store, root, index);
    let mut vs = VectorStore::new(chunks);
    let out = default_vector_path(root);
    vs.save_lexical(&out, Some(root), Some(index))?;
    Ok(vs)
}

/// Embed an existing lexical index when API key is available.
pub fn embed_index(root: &Path, index: &IndexResult) -> Result<(), String> {
    if !is_embeddings_configured() {
        return Err("Embeddings not configured".into());
    }
    let path = default_vector_path(root);
    let mut vs = if path.is_file() {
        VectorStore::load(&path)
    } else {
        load_vector_store(root, Some(index))
    };
    if vs.chunks.is_empty() {
        return Err("No lexical chunks to embed".into());
    }
    vs.embed_all()?;
    vs.save_semantic(&path, Some(root), Some(index))?;
    Ok(())
}

/// Full semantic build: lexical chunks + embeddings.
pub fn build_rag_index(
    store: &EstateSnapshot,
    root: &Path,
    index: &IndexResult,
) -> Result<VectorStore, String> {
    let mut vs = build_lexical_index(store, root, index)?;
    if is_embeddings_configured() {
        vs.embed_all()?;
        let out = default_vector_path(root);
        vs.save_semantic(&out, Some(root), Some(index))?;
    }
    Ok(vs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use reliq_workspace::IndexResult;
    use std::collections::HashMap;

    #[test]
    fn build_lexical_index_succeeds_without_embeddings() {
        let root = std::env::temp_dir().join(format!("reliq_lexical_test_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&root);
        let store = EstateSnapshot::empty(&root);
        let index = IndexResult {
            root: root.to_string_lossy().to_string(),
            files: vec![],
            by_extension: HashMap::new(),
            scan_seconds: 0.0,
            skipped_dirs: 0,
        };
        let vs = build_lexical_index(&store, &root, &index).expect("lexical build");
        assert!(vs.has_chunks());
        assert!(default_vector_path(&root).is_file());
        let _ = std::fs::remove_dir_all(&root);
    }
}
