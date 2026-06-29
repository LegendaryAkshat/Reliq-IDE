//! Build vector index from knowledge base + source snippets.

use std::path::Path;

use reliq_workspace::{dependents_of, EstateQueryEngine, EstateSnapshot, IndexResult};

use crate::config::get_openai_api_key;
use crate::vector_store::{default_vector_path, VectorChunk, VectorStore};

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
        ent.source_files.iter().take(3).cloned().collect::<Vec<_>>().join(", "),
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
    let priority_ext = ["cbl", "sqb", "cpy", "jcl", "prc", "sql", "py", "sh"];
    let mut count = 0;
    for ext in priority_ext {
        for entry in index.by_extension.get(ext).into_iter().flatten() {
            if count >= limit {
                return chunks;
            }
            let path = root.join(&entry.relative_path);
            if !path.is_file() {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else { continue };
            if text.chars().take(5).any(|c| c == '\0') {
                continue;
            }
            let header: String = text.lines().take(80).collect::<Vec<_>>().join("\n");
            let mut metadata = serde_json::Map::new();
            metadata.insert("path".into(), serde_json::json!(path.to_string_lossy()));
            metadata.insert("extension".into(), serde_json::json!(ext));
            metadata.insert("type".into(), serde_json::json!("source"));
            chunks.push(VectorChunk {
                id: format!("file:{path:?}"),
                text: format!("Source file {} ({ext}):\n{}", path.file_name().unwrap_or_default().to_string_lossy(), &header.chars().take(6000).collect::<String>()),
                metadata,
            });
            count += 1;
        }
    }
    chunks
}

pub fn build_rag_index(
    store: &EstateSnapshot,
    root: &Path,
    index: &IndexResult,
) -> Result<VectorStore, String> {
    if get_openai_api_key().is_none() {
        return Err("OPENAI_KEY not set".into());
    }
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
    chunks.extend(chunks_from_files(root, index, 150));

    let mut vs = VectorStore::new(chunks);
    vs.embed_all()?;
    let out = default_vector_path(root);
    vs.save(&out, Some(root), Some(index))?;
    Ok(vs)
}
