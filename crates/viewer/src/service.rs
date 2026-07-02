//! Viewer dispatch — pure Rust COBOL/JCL flow analysis with SQLite layout cache.

use std::path::Path;

use reliq_cache_db::CacheDb;
use reliq_workspace::IndexResult;
use serde_json::{json, Value};

use crate::cobol::{analyze_cobol_viewer, build_cobol_graph_payload};
use crate::html::build_viewer_html;
use crate::jcl::{analyze_jcl_viewer, build_jcl_graph_payload};

const JCL_EXTS: &[&str] = &["jcl", "prc", "proc"];
const COBOL_EXTS: &[&str] = &["cbl", "cob", "cobol", "sqb", "cpy"];

fn normalize_theme(theme: &str) -> &str {
    let t = theme.to_lowercase();
    if t == "light" || t == "graphite-light" {
        "light"
    } else {
        "dark"
    }
}

fn viewer_kind(ext: &str) -> &'static str {
    if JCL_EXTS.contains(&ext) {
        "jcl"
    } else if COBOL_EXTS.contains(&ext) {
        "cobol"
    } else {
        "generic"
    }
}

fn cache_root<'a>(root: &'a Path, full_path: &'a Path) -> &'a Path {
    if root.is_dir() {
        root
    } else {
        full_path.parent().unwrap_or(root)
    }
}

fn value_array(v: Option<&Value>) -> Vec<Value> {
    v.and_then(|x| x.as_array()).cloned().unwrap_or_default()
}

fn jcl_cache_has_graph(layout: &Value) -> bool {
    layout
        .get("nodes")
        .and_then(|n| n.as_array())
        .is_some_and(|nodes| !nodes.is_empty())
}

fn cobol_cache_has_graph(layout: &Value) -> bool {
    if layout
        .get("para_nodes")
        .and_then(|n| n.as_array())
        .is_some_and(|nodes| !nodes.is_empty())
    {
        return true;
    }
    layout
        .get("program_meta")
        .and_then(|m| m.get("type"))
        .and_then(|t| t.as_str())
        == Some("COPYBOOK")
}

/// Build viewer API response matching Python `get_viewer`.
pub fn build_viewer_response(
    root: &Path,
    rel_path: &str,
    content: &str,
    name: &str,
    ext: &str,
    theme: &str,
    index: Option<&IndexResult>,
    force_refresh: bool,
) -> Value {
    let ext = ext.to_lowercase();
    let theme = normalize_theme(theme);
    let kind = viewer_kind(&ext);
    let full_path = root.join(rel_path);
    let db = CacheDb::new(cache_root(root, &full_path));
    if force_refresh {
        db.delete_viewer_cache(&full_path);
    }

    if JCL_EXTS.contains(&ext.as_str()) {
        if !force_refresh {
            if let Some(hit) = db.get_viewer_cache(&full_path, "jcl") {
                let layout = hit.layout.unwrap_or(json!({}));
                if jcl_cache_has_graph(&layout) {
                    let nodes = value_array(layout.get("nodes"));
                    let edges = value_array(layout.get("edges"));
                    let related_map: std::collections::HashMap<String, Value> = hit
                        .related
                        .as_object()
                        .map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
                        .unwrap_or_default();
                    let graph = build_jcl_graph_payload(
                        &nodes,
                        &edges,
                        &related_map,
                        &hit.summary_html,
                        Some(theme),
                    );
                    let html = build_viewer_html(content, name, &ext, theme);
                    return json!({
                        "path": rel_path,
                        "kind": "jcl",
                        "html": html,
                        "graph": graph,
                        "summary_html": hit.summary_html,
                    });
                }
            }
        }

        let (_result, related, nodes, edges, panels, summary_html) =
            analyze_jcl_viewer(content, &full_path, root, index);
        db.put_viewer_cache(
            &full_path,
            "jcl",
            &json!({ "nodes": nodes, "edges": edges }),
            &summary_html,
            &panels,
            &json!(related),
        );
        let graph = build_jcl_graph_payload(&nodes, &edges, &related, &summary_html, Some(theme));
        let html = build_viewer_html(content, name, &ext, theme);
        return json!({
            "path": rel_path,
            "kind": "jcl",
            "html": html,
            "graph": graph,
            "summary_html": summary_html,
        });
    }

    if COBOL_EXTS.contains(&ext.as_str()) {
        if !force_refresh {
            if let Some(hit) = db.get_viewer_cache(&full_path, "cobol") {
                let layout = hit.layout.unwrap_or(json!({}));
                if cobol_cache_has_graph(&layout) {
                    let graph = build_cobol_graph_payload(&layout, theme);
                    let html = build_viewer_html(content, name, &ext, theme);
                    return json!({
                        "path": rel_path,
                        "kind": "cobol",
                        "html": html,
                        "graph": graph,
                        "summary_html": hit.summary_html,
                    });
                }
            }
        }

        let (_result, layout, summary_html) = analyze_cobol_viewer(content, &full_path, root);
        db.put_viewer_cache(
            &full_path,
            "cobol",
            &layout,
            &summary_html,
            &json!({}),
            &json!({}),
        );
        let graph = build_cobol_graph_payload(&layout, theme);
        let html = build_viewer_html(content, name, &ext, theme);
        return json!({
            "path": rel_path,
            "kind": "cobol",
            "html": html,
            "graph": graph,
            "summary_html": summary_html,
        });
    }

    let html = build_viewer_html(content, name, &ext, theme);
    json!({
        "path": rel_path,
        "kind": kind,
        "html": html,
        "graph": null,
        "summary_html": null,
    })
}
