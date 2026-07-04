//! COBOL flow viewer — layout, graph payload, analysis entry point.

mod graph;
mod layout;
mod summary;

pub use graph::build_cobol_graph_payload;
pub use layout::layout_cobol_flowchart;
pub use summary::build_graph_summary;

use std::path::Path;

use reliq_cobol_engine::COBOLAnalysisEngine;
use reliq_cobol_engine::output::AnalysisResult;
use serde_json::Value;

/// Analyze COBOL source and produce layout + summary for the viewer API.
pub fn analyze_cobol_viewer(
    content: &str,
    path: &Path,
    root: &Path,
) -> (AnalysisResult, Value, String) {
    let mut engine = COBOLAnalysisEngine::new();
    if root.is_dir() {
        for entry in walkdir_lite(root, &["cpy", "copy"]) {
            engine.add_copy_library(&entry);
        }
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
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let is_copybook = ext == "cpy";

    let result = engine.analyze_source(content, &source_file, &member_name, Some(is_copybook));
    let layout = layout_cobol_flowchart(&result, Some(&engine.catalog));
    let summary_html = build_graph_summary(&result);
    (result, layout, summary_html)
}

fn walkdir_lite(root: &Path, exts: &[&str]) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(read) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in read.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if path
                    .file_name()
                    .is_some_and(|n| !n.to_string_lossy().starts_with('.'))
                {
                    stack.push(path);
                }
            } else if path
                .extension()
                .is_some_and(|e| exts.contains(&e.to_string_lossy().to_lowercase().as_str()))
            {
                out.push(path);
            }
        }
    }
    out
}
