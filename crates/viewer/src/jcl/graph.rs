//! Canvas-ready JCL flow graph payload (ported from build_jcl_graph_payload).

use std::collections::HashMap;

use serde_json::{Value, json};

use super::layout::{SECTION_GAP, compact_graph_sections};

pub const TYPE_COLORS: &[(&str, &str, &str)] = &[
    ("Job", "#1f3a5f", "#539bf5"),
    ("Step", "#3d2a14", "#e8a54e"),
    ("Program", "#1a3d2e", "#57ab5a"),
    ("Utility", "#3d1a2a", "#f47067"),
    ("PROC", "#2a1a3d", "#dcbdfb"),
    ("PROC_GROUP", "#2a1a3d", "#dcbdfb"),
    ("PSB", "#1a3d3d", "#56d4dd"),
    ("DBD", "#1a3d3d", "#56d4dd"),
    ("Dataset", "#1a2840", "#539bf5"),
    ("DD", "#2a2040", "#bc8cff"),
    ("DDDummy", "#2a2414", "#e8a54e"),
    ("DDSysout", "#142838", "#6cb6ff"),
    ("DDInstream", "#142a2a", "#56d4dd"),
    ("DDDataset", "#281a38", "#dcbdfb"),
    ("SQL", "#1a3d2e", "#57ab5a"),
    ("Instream", "#1a2848", "#6cb6ff"),
    ("LoadLibrary", "#3d1a28", "#f47067"),
    ("End", "#1a2a1a", "#3fb950"),
    ("InputFeed", "#1a2840", "#539bf5"),
    ("OutputFeed", "#3d2a14", "#e8a54e"),
    ("GDG", "#2a2048", "#bc8cff"),
    ("Db2Table", "#1a3d2e", "#57ab5a"),
    ("DB2_TABLE", "#1a3d2e", "#57ab5a"),
    ("SQLTransformation", "#1a2848", "#6cb6ff"),
    ("SQL_TRANSFORMATION", "#1a2848", "#6cb6ff"),
    ("DeleteOperation", "#3d1a1a", "#f47067"),
    ("DELETE_OPERATION", "#3d1a1a", "#f47067"),
    ("LogOutput", "#142838", "#6cb6ff"),
    ("LOG_OUTPUT", "#142838", "#6cb6ff"),
    ("Library", "#3d1a28", "#f47067"),
    ("LIBRARY", "#3d1a28", "#f47067"),
    ("CONTROL_STREAM", "#2a2040", "#bc8cff"),
    ("DATASET", "#1a2840", "#539bf5"),
    ("JOB", "#1f3a5f", "#539bf5"),
    ("STEP", "#3d2a14", "#e8a54e"),
    ("UTILITY", "#3d1a2a", "#f47067"),
    ("PROGRAM", "#1a3d2e", "#57ab5a"),
    ("PHASE_GROUP", "#2a2414", "#c69026"),
    ("END", "#1a2a1a", "#3fb950"),
];

pub fn graph_ui_themes() -> Value {
    json!({
        "dark": {
            "bg": "#0d0c0c",
            "edge": "#52525b",
            "edgeLabel": "#a1a1aa",
            "edgeInput": "#0ea5e9",
            "edgeInputLabel": "#38bdf8",
            "edgeOutput": "#eab308",
            "edgeOutputLabel": "#fbbf24",
            "edgeExec": "#22c55e",
            "edgeExecLabel": "#4ade80",
            "sectionFill": "rgba(255, 255, 255, 0.02)",
            "sectionText": "#a1a1aa",
            "sectionBorder": "rgba(255, 255, 255, 0.06)",
            "nodeText": "#fafafa",
            "nodeSubtext": "#a1a1aa",
            "select": "#0ea5e9",
        },
        "light": {
            "bg": "#f5f5f5",
            "edge": "#737373",
            "edgeLabel": "#5c5c5c",
            "edgeInput": "#0078d4",
            "edgeInputLabel": "#106ebe",
            "edgeOutput": "#ca5010",
            "edgeOutputLabel": "#b45309",
            "edgeExec": "#107c10",
            "edgeExecLabel": "#0e700e",
            "sectionFill": "rgba(0, 0, 0, 0.02)",
            "sectionText": "#5c5c5c",
            "sectionBorder": "rgba(0, 0, 0, 0.08)",
            "nodeText": "#242424",
            "nodeSubtext": "#5c5c5c",
            "select": "#0078d4",
        }
    })
}

fn type_colors_json() -> Value {
    let mut map = serde_json::Map::new();
    for (k, bg, fg) in TYPE_COLORS {
        map.insert(k.to_string(), json!([bg, fg]));
    }
    Value::Object(map)
}

fn build_jcl_ext_map(related: &HashMap<String, Value>) -> Value {
    let mut ext_map = serde_json::Map::new();
    for (rel_path, info) in related {
        let normalized = rel_path.replace('\\', "/");
        if let Some(name) = info.get("name").and_then(|n| n.as_str())
            && let Some(stem) = std::path::Path::new(name)
                .file_stem()
                .and_then(|s| s.to_str())
            {
                ext_map.insert(stem.to_lowercase(), json!(normalized));
            }
        if let Some(node_ids) = info.get("node_ids").and_then(|n| n.as_array()) {
            for nid in node_ids {
                if let Some(name) = info.get("name").and_then(|n| n.as_str())
                    && let Some(stem) = std::path::Path::new(name)
                        .file_stem()
                        .and_then(|s| s.to_str())
                    {
                        ext_map.insert(stem.to_lowercase(), json!(normalized));
                    }
                let _ = nid;
            }
        }
    }
    Value::Object(ext_map)
}

/// Canvas-ready JCL flow graph for React Flow clients.
pub fn build_jcl_graph_payload(
    nodes: &[Value],
    edges: &[Value],
    related: &HashMap<String, Value>,
    summary_html: &str,
    theme: Option<&str>,
) -> Value {
    let theme = theme.unwrap_or("dark");
    let mut nodes_copy: Vec<Value> = nodes.to_vec();

    let graph_h = nodes_copy
        .iter()
        .map(|n| n["y"].as_i64().unwrap_or(0) + n["h"].as_i64().unwrap_or(0) + 80)
        .max()
        .unwrap_or(400)
        .max(400);

    let (active_sections, graph_w) = compact_graph_sections(&mut nodes_copy);

    let swimlanes: Vec<Value> = active_sections
        .iter()
        .map(|sec| {
            json!({
                "id": sec["label"].as_str().unwrap_or("").to_lowercase().replace(' ', "_"),
                "label": sec["label"],
                "x": sec["x"],
                "w": sec["w"],
            })
        })
        .collect();

    let themes = graph_ui_themes();
    let ui = if theme == "light" {
        themes["light"].clone()
    } else {
        themes["dark"].clone()
    };

    let related_names: serde_json::Map<String, Value> = related
        .iter()
        .filter_map(|(k, v)| {
            v.get("name")
                .and_then(|n| n.as_str())
                .map(|name| (k.clone(), json!(name)))
        })
        .collect();

    json!({
        "nodes": nodes_copy,
        "edges": edges,
        "sections": active_sections,
        "swimlanes": swimlanes,
        "baseW": graph_w,
        "baseH": graph_h,
        "sectionGap": SECTION_GAP,
        "colors": type_colors_json(),
        "themes": themes,
        "ui": ui,
        "extMap": build_jcl_ext_map(related),
        "related": related_names,
        "summaryHtml": summary_html,
    })
}
