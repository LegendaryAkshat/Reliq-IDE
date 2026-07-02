//! JCL flow viewer — layout, graph payload, and analysis entry point.

mod classify;
pub mod graph;
mod layout;
mod related;
mod summary;

pub use classify::{classify_dd, edge_label_for_dd_type, normalize_dsn, parse_dsn, DdType, DsnInfo};
pub use graph::build_jcl_graph_payload;
pub use layout::layout_flow_graph;
pub use related::{build_file_panels, enrich_file_meta, find_include_libraries, find_proc_libraries, resolve_related_files};
pub use summary::build_graph_summary;

use std::collections::HashMap;
use std::path::Path;

use reliq_jcl_engine::models::output::AnalysisResult;
use reliq_jcl_engine::JCLAnalysisEngine;
use reliq_workspace::IndexResult;
use serde_json::Value;

/// Analyze JCL source and produce viewer layout nodes, edges, related files, panels, and summary HTML.
pub fn analyze_jcl_viewer(
    content: &str,
    path: &Path,
    root: &Path,
    index: Option<&IndexResult>,
) -> (
    AnalysisResult,
    HashMap<String, Value>,
    Vec<Value>,
    Vec<Value>,
    Value,
    String,
) {
    let mut engine = JCLAnalysisEngine::new();
    if root.is_dir() {
        for pp in find_proc_libraries(root) {
            engine.add_proc_library(&pp);
        }
        for ip in find_include_libraries(root) {
            engine.add_include_library(&ip);
        }
        engine.preload_root(root);
    }

    let source_file = path
        .canonicalize()
        .unwrap_or_else(|_| path.to_path_buf())
        .to_string_lossy()
        .to_string();
    let member_name = path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();

    let mut result = engine.analyze_source(content, &source_file, &member_name);
    if result.jobs.is_empty() {
        if let Some(proc) = result.procs.first() {
            result
                .summaries
                .push(summary::build_proc_summary(proc, &source_file));
        }
    }
    let related = resolve_related_files(&result, index, Some(root));
    let file_meta = enrich_file_meta(&related, index, path.parent().unwrap_or(root));
    let panels = build_file_panels(&file_meta, path);
    let (nodes, edges) = layout_flow_graph(&result);
    let summary_html = build_graph_summary(&result);
    (result, related, nodes, edges, panels, summary_html)
}
