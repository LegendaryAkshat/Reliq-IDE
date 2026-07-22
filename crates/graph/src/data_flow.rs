//! Program-level data-flow / field lineage from estate snapshot.
//!
//! Prefers edges already stored on the estate (MOVE / COMPUTE / READS_*/WRITES_*).
//! Falls back to reconstructing edges from paragraph entity properties when present.

use reliq_workspace::{EstateSnapshot, dependencies_of, resolve_entity};
use serde_json::{Value, json};

const FLOW_RELS: &[&str] = &[
    "MOVE",
    "COMPUTE",
    "ADD",
    "SUBTRACT",
    "MULTIPLY",
    "DIVIDE",
    "READS_FILE",
    "WRITES_FILE",
    "READS_TABLE",
    "WRITES_TABLE",
    "UPDATES_TABLE",
    "DATA_FLOW",
    "TRANSFORMS",
];

/// Return field/data lineage for a program, reconstructing from estate when needed.
pub fn program_data_flow(store: &EstateSnapshot, program_name: &str) -> Value {
    let name = program_name.trim();
    let Some((program, program_id)) = resolve_entity(store, "program", name) else {
        return json!({
            "program": name.to_uppercase(),
            "source": "none",
            "edges": [],
            "warnings": [format!("Program not found in estate: {name}")],
        });
    };

    // 1) Prefer explicit data_flow property (e.g. from cobol-engine analysis cached on entity).
    if let Some(df) = program.properties.get("data_flow") {
        return json!({
            "program": program.name,
            "source": "entity_property",
            "edges": df,
            "warnings": [],
        });
    }

    let mut edges: Vec<Value> = Vec::new();

    // 2) Edges from program to files/tables (I/O) and any FLOW_RELS.
    for edge in dependencies_of(store, &program_id) {
        if !FLOW_RELS.contains(&edge.rel_type.as_str())
            && !edge.rel_type.starts_with("READS_")
            && !edge.rel_type.starts_with("WRITES_")
            && !edge.rel_type.starts_with("UPDATES_")
        {
            continue;
        }
        let target = store
            .entities
            .get(&edge.to_id)
            .map(|e| e.name.clone())
            .unwrap_or_else(|| edge.to_id.clone());
        edges.push(json!({
            "source": program.name,
            "target": target,
            "operation": edge.rel_type,
            "paragraph": Value::Null,
            "expression": Value::Null,
            "source_file": edge.source_file,
            "line": edge.line,
        }));
    }

    // 3) Reconstruct from child paragraph entities' move/compute properties.
    for ent in store.entities.values() {
        if ent.kind != "paragraph" {
            continue;
        }
        let parent = ent
            .properties
            .get("program")
            .or(ent.properties.get("parent_program"))
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if !parent.eq_ignore_ascii_case(&program.name) && !ent.id.contains(&program.name) {
            // Also accept paragraphs whose id is program:NAME:paragraph:...
            if !ent.id.to_uppercase().contains(&program.name.to_uppercase()) {
                continue;
            }
        }
        let pname = ent.name.clone();
        if let Some(arr) = ent.properties.get("moves").and_then(|v| v.as_array()) {
            for mv in arr {
                let sources = mv
                    .get("sources")
                    .and_then(|v| v.as_array())
                    .cloned()
                    .unwrap_or_default();
                let targets = mv
                    .get("targets")
                    .and_then(|v| v.as_array())
                    .cloned()
                    .unwrap_or_default();
                for src in &sources {
                    for tgt in &targets {
                        edges.push(json!({
                            "source": src.as_str().unwrap_or("?").to_uppercase(),
                            "target": tgt.as_str().unwrap_or("?").to_uppercase(),
                            "operation": "MOVE",
                            "paragraph": pname,
                            "expression": Value::Null,
                        }));
                    }
                }
            }
        }
        if let Some(arr) = ent.properties.get("computes").and_then(|v| v.as_array()) {
            for cp in arr {
                let target = cp
                    .get("target")
                    .and_then(|v| v.as_str())
                    .unwrap_or("?")
                    .to_uppercase();
                let operands = cp
                    .get("operands")
                    .and_then(|v| v.as_array())
                    .cloned()
                    .unwrap_or_default();
                if operands.is_empty() {
                    edges.push(json!({
                        "source": cp.get("expression").and_then(|v| v.as_str()).unwrap_or("?"),
                        "target": target,
                        "operation": "COMPUTE",
                        "paragraph": pname,
                        "expression": cp.get("expression").cloned().unwrap_or(Value::Null),
                    }));
                } else {
                    for op in &operands {
                        edges.push(json!({
                            "source": op.as_str().unwrap_or("?").to_uppercase(),
                            "target": target,
                            "operation": "COMPUTE",
                            "paragraph": pname,
                            "expression": cp.get("expression").cloned().unwrap_or(Value::Null),
                        }));
                    }
                }
            }
        }
        // Generic data_flow array on paragraph
        if let Some(arr) = ent.properties.get("data_flow").and_then(|v| v.as_array()) {
            for e in arr {
                edges.push(e.clone());
            }
        }
    }

    let source = if edges.is_empty() {
        "reconstructed_empty"
    } else {
        "estate_edges_and_paragraphs"
    };
    let warnings = if edges.is_empty() {
        vec![
            "No data-flow edges found; re-analyze the program or ensure cobol-engine data_flow is stored on the estate."
                .to_string(),
        ]
    } else {
        vec![]
    };

    json!({
        "program": program.name,
        "source": source,
        "edges": edges,
        "edge_count": edges.len(),
        "warnings": warnings,
    })
}
