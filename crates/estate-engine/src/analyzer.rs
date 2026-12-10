use std::collections::HashMap;
use std::path::{Path, PathBuf};

use chrono::Utc;
use rayon::prelude::*;
use reliq_cache_db::{CacheDb, FileAnalysisWrite, index_fingerprint};
use reliq_cobol_engine::COBOLAnalysisEngine;
use reliq_jcl_engine::JCLAnalysisEngine;
use reliq_workspace::{
    AdapterArtifacts, DependencyEdge, EstateEntity, EstateSnapshot, FileRecord, IndexResult,
};

use crate::adapters::{EngineContext, analyze_file_for_estate, jcl_estate_artifacts_from_analysis};
use crate::registry::analyzable_extensions;

pub type ProgressCallback = Box<dyn Fn(usize, usize, &str) + Send>;
pub type PartialSnapshotCallback = Box<dyn Fn(&EstateSnapshot) + Send>;

pub struct EstateAnalyzer {
    root: PathBuf,
    cobol_engine: COBOLAnalysisEngine,
    jcl_engine: JCLAnalysisEngine,
}

impl EstateAnalyzer {
    pub fn new(root: &Path) -> Self {
        let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
        let mut cobol_engine = COBOLAnalysisEngine::new();
        let mut jcl_engine = JCLAnalysisEngine::new();
        Self::setup_libraries(&root, &mut cobol_engine, &mut jcl_engine);
        Self {
            root,
            cobol_engine,
            jcl_engine,
        }
    }

    fn setup_libraries(root: &Path, cobol: &mut COBOLAnalysisEngine, jcl: &mut JCLAnalysisEngine) {
        for entry in walkdir_light(root) {
            let name = entry
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_lowercase();
            if matches!(name.as_str(), "cpy" | "copy" | "copybook" | "copybooks") {
                cobol.add_copy_library(&entry);
            }
            if matches!(name.as_str(), "proc" | "procs" | "prc") {
                jcl.add_proc_library(&entry);
            }
            if matches!(name.as_str(), "include" | "includes" | "inc" | "jcllib") {
                jcl.add_include_library(&entry);
            }
        }
        jcl.preload_root(root);
    }

    pub fn analyze_index(
        &mut self,
        index: &IndexResult,
        force_rebuild: bool,
        progress: Option<ProgressCallback>,
        partial: Option<PartialSnapshotCallback>,
    ) -> EstateSnapshot {
        let db = CacheDb::new(&self.root);
        let fp = index_fingerprint(index, None);

        if !force_rebuild
            && let Some(mut snap) = db.load_estate(Some(&fp))
            && !snap.entities.is_empty()
        {
            snap.rebuild_adjacency();
            return snap;
        }

        if force_rebuild {
            db.clear_estate();
        }

        let allowed: std::collections::HashSet<&str> =
            analyzable_extensions().into_iter().collect();
        let mut files: Vec<PathBuf> = Vec::new();
        for (ext, entries) in &index.by_extension {
            if !allowed.contains(ext.as_str()) {
                continue;
            }
            for entry in entries {
                let path = Path::new(&index.root).join(&entry.relative_path);
                if path.is_file() {
                    files.push(path);
                }
            }
        }

        let total = files.len();

        // Parallel cache lookups. COBOL/JCL engines are not Sync, so uncached
        // analysis stays sequential below; cached hits only need SQLite reads.
        let mut cached_by_idx: Vec<Option<AdapterArtifacts>> = vec![None; total];
        if !force_rebuild {
            let hits: Vec<(usize, AdapterArtifacts)> = files
                .par_iter()
                .enumerate()
                .filter_map(|(i, path)| {
                    db.get_file_analysis(path)
                        .and_then(|cached| artifacts_from_cache(path, &cached))
                        .map(|art| (i, art))
                })
                .collect();
            for (i, art) in hits {
                cached_by_idx[i] = Some(art);
            }
        }

        let mut snap = EstateSnapshot::empty(&self.root);
        let mut jcl_summaries = Vec::new();
        let mut jcl_errors = Vec::new();
        let mut pending_writes: Vec<FileAnalysisWrite> = Vec::new();

        for (i, path) in files.iter().enumerate() {
            if let Some(ref cb) = progress {
                cb(i + 1, total, &path.to_string_lossy());
            }

            let art = if let Some(art) = cached_by_idx[i].take() {
                art
            } else {
                let art = analyze_uncached(
                    path,
                    &self.cobol_engine,
                    &mut self.jcl_engine,
                    &mut jcl_summaries,
                    &mut jcl_errors,
                );
                let (entities, edges) = artifacts_to_cache(&art);
                pending_writes.push(FileAnalysisWrite {
                    path: path.clone(),
                    engine: art.engine.clone(),
                    line_count: art.line_count,
                    is_entry_point: art.is_entry_point,
                    errors: art.errors.clone(),
                    entities,
                    edges,
                    payload: if art.parse_warnings.is_empty() {
                        None
                    } else {
                        Some(serde_json::json!({ "parse_warnings": art.parse_warnings }))
                    },
                });
                art
            };

            merge_artifacts(&mut snap, &art);
            if let Some(ref cb) = partial
                && ((i + 1) % 10 == 0 || i + 1 == total)
            {
                cb(&snap);
            }
        }

        // Batch SQLite writes for newly analyzed files.
        db.put_file_analyses(&pending_writes);

        infer_entry_points(&mut snap);
        reliq_workspace::emit_cross_job_lineage_edges(&mut snap);
        recompute_stats(&mut snap);
        snap.rebuild_adjacency();
        persist_estate(&db, &mut snap, &fp);
        persist_jcl_estate_batch(&db, &jcl_summaries, &jcl_errors, &fp, force_rebuild);
        snap
    }
}

fn analyze_uncached(
    path: &Path,
    cobol: &COBOLAnalysisEngine,
    jcl: &mut JCLAnalysisEngine,
    jcl_summaries: &mut Vec<reliq_jcl_engine::models::output::JobSummary>,
    jcl_errors: &mut Vec<String>,
) -> AdapterArtifacts {
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if matches!(ext.as_str(), "jcl" | "prc" | "proc") {
        let result = jcl.analyze_file(path);
        let artifacts = jcl_estate_artifacts_from_analysis(path, &result);
        jcl_summaries.extend(result.summaries);
        jcl_errors.extend(result.errors);
        return artifacts;
    }
    let mut ctx = EngineContext { cobol, jcl };
    analyze_file_for_estate(path, &mut ctx)
}

fn persist_jcl_estate_batch(
    db: &CacheDb,
    summaries: &[reliq_jcl_engine::models::output::JobSummary],
    errors: &[String],
    index_fp: &str,
    force_rebuild: bool,
) {
    if !force_rebuild && db.load_jcl_batch(index_fp).is_some() {
        return;
    }

    let summaries_json = serde_json::to_value(summaries).unwrap_or_else(|_| serde_json::json!([]));
    db.save_jcl_batch(&summaries_json, errors, index_fp);
}

fn walkdir_light(root: &Path) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                    if !name.starts_with('.') && name != "node_modules" && name != "target" {
                        stack.push(path.clone());
                        dirs.push(path);
                    }
                }
            }
        }
    }
    dirs
}

fn artifacts_from_cache(path: &Path, cached: &serde_json::Value) -> Option<AdapterArtifacts> {
    let ext = path.extension()?.to_string_lossy().to_lowercase();
    let entities: Vec<EstateEntity> =
        serde_json::from_value(cached.get("entities")?.clone()).ok()?;
    let edges: Vec<DependencyEdge> = serde_json::from_value(cached.get("edges")?.clone()).ok()?;
    Some(AdapterArtifacts {
        source_file: path.to_string_lossy().to_string(),
        extension: ext,
        engine: cached.get("engine")?.as_str()?.to_string(),
        line_count: cached.get("line_count")?.as_u64()? as usize,
        byte_size: path.metadata().ok()?.len() as usize,
        is_entry_point: cached.get("is_entry_point")?.as_bool().unwrap_or(false),
        errors: serde_json::from_value(
            cached
                .get("errors")
                .cloned()
                .unwrap_or(serde_json::json!([])),
        )
        .ok()?,
        parse_warnings: {
            let from_field: Vec<String> = serde_json::from_value(
                cached
                    .get("parse_warnings")
                    .cloned()
                    .unwrap_or(serde_json::json!([])),
            )
            .unwrap_or_default();
            if !from_field.is_empty() {
                from_field
            } else {
                cached
                    .get("payload")
                    .and_then(|p| p.get("parse_warnings"))
                    .and_then(|v| serde_json::from_value::<Vec<String>>(v.clone()).ok())
                    .unwrap_or_default()
            }
        },
        entities,
        edges,
    })
}

fn artifacts_to_cache(art: &AdapterArtifacts) -> (Vec<serde_json::Value>, Vec<serde_json::Value>) {
    let entities: Vec<serde_json::Value> = art
        .entities
        .iter()
        .map(|e| serde_json::to_value(e).unwrap())
        .collect();
    let edges: Vec<serde_json::Value> = art
        .edges
        .iter()
        .map(|e| serde_json::to_value(e).unwrap())
        .collect();
    (entities, edges)
}

fn merge_artifacts(snap: &mut EstateSnapshot, art: &AdapterArtifacts) {
    for ent in &art.entities {
        snap.entities
            .entry(ent.id.clone())
            .and_modify(|e| {
                for sf in &ent.source_files {
                    if !e.source_files.contains(sf) {
                        e.source_files.push(sf.clone());
                    }
                }
            })
            .or_insert_with(|| ent.clone());
    }
    for edge in &art.edges {
        if !snap.edges.iter().any(|e| {
            e.from_id == edge.from_id && e.to_id == edge.to_id && e.rel_type == edge.rel_type
        }) {
            snap.edges.push(edge.clone());
        }
    }
    snap.files.insert(
        art.source_file.clone(),
        FileRecord {
            path: art.source_file.clone(),
            extension: art.extension.clone(),
            engine: art.engine.clone(),
            line_count: art.line_count,
            byte_size: art.byte_size,
            is_entry_point: art.is_entry_point,
            analyzed: art.errors.is_empty(),
            errors: art.errors.clone(),
            parse_warnings: art.parse_warnings.clone(),
        },
    );
}

fn infer_entry_points(snap: &mut EstateSnapshot) {
    let mut called = std::collections::HashSet::new();
    for edge in &snap.edges {
        if matches!(edge.rel_type.as_str(), "CALLS" | "EXECUTES" | "INVOKES") {
            called.insert(edge.to_id.clone());
        }
    }
    for ent in snap.entities.values_mut() {
        if ent.kind == "program" && !called.contains(&ent.id) {
            ent.properties
                .insert("is_entry_point".into(), serde_json::json!(true));
            for sf in &ent.source_files {
                if let Some(rec) = snap.files.get_mut(sf) {
                    rec.is_entry_point = true;
                }
            }
        }
    }
}

pub fn recompute_stats(snap: &mut EstateSnapshot) {
    let mut by_kind: HashMap<String, usize> = HashMap::new();
    let mut by_rel: HashMap<String, usize> = HashMap::new();
    for ent in snap.entities.values() {
        *by_kind.entry(ent.kind.clone()).or_insert(0) += 1;
    }
    for edge in &snap.edges {
        *by_rel.entry(edge.rel_type.clone()).or_insert(0) += 1;
    }
    let total_lines: usize = snap.files.values().map(|f| f.line_count).sum();
    let entry_points: Vec<String> = snap
        .files
        .values()
        .filter(|f| f.is_entry_point)
        .map(|f| f.path.clone())
        .collect();
    snap.stats.insert(
        "entity_count".into(),
        serde_json::json!(snap.entities.len()),
    );
    snap.stats
        .insert("edge_count".into(), serde_json::json!(snap.edges.len()));
    snap.stats
        .insert("file_count".into(), serde_json::json!(snap.files.len()));
    snap.stats
        .insert("total_lines".into(), serde_json::json!(total_lines));
    snap.stats.insert(
        "entities_by_kind".into(),
        serde_json::to_value(&by_kind).unwrap(),
    );
    snap.stats.insert(
        "edges_by_rel".into(),
        serde_json::to_value(&by_rel).unwrap(),
    );
    snap.stats.insert(
        "entry_point_count".into(),
        serde_json::json!(entry_points.len()),
    );
    snap.stats
        .insert("entry_points".into(), serde_json::json!(entry_points));
    snap.built_at = Utc::now().to_rfc3339();
}

fn persist_estate(db: &CacheDb, snap: &mut EstateSnapshot, fp: &str) {
    recompute_stats(snap);
    snap.rebuild_adjacency();
    snap.stats
        .insert("analyzed_revision".into(), serde_json::json!(fp));
    db.save_estate(snap, fp);
    let json_path =
        reliq_config::project_data_dir(Path::new(&snap.root)).join("estate_knowledge.json");
    if let Some(parent) = json_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(serialized) = serde_json::to_string_pretty(snap) {
        let _ = std::fs::write(&json_path, serialized);
    }
}

pub fn load_or_build_estate(
    root: &Path,
    index: &IndexResult,
    force_rebuild: bool,
    progress: Option<ProgressCallback>,
    partial: Option<PartialSnapshotCallback>,
) -> EstateSnapshot {
    let db = CacheDb::new(root);
    let fp = index_fingerprint(index, None);

    if !force_rebuild {
        if let Some(mut snap) = db.load_estate(Some(&fp))
            && !snap.entities.is_empty()
        {
            snap.rebuild_adjacency();
            return snap;
        }
        let json_path = reliq_config::project_data_dir(root).join("estate_knowledge.json");
        if json_path.is_file()
            && let Ok(content) = std::fs::read_to_string(&json_path)
            && let Ok(mut snap) = serde_json::from_str::<EstateSnapshot>(&content)
            && snap.root == root.to_string_lossy()
            && !snap.entities.is_empty()
        {
            snap.rebuild_adjacency();
            db.save_estate(&snap, &fp);
            return snap;
        }
    }

    let mut analyzer = EstateAnalyzer::new(root);
    analyzer.analyze_index(index, force_rebuild, progress, partial)
}
