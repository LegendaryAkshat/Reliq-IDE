use std::time::Instant;

use reliq_workspace::{entities_by_kind, EstateSnapshot};
use serde_json::{json, Value};

/// Scored entry point discovery (mirrors `ir_platform.entry_points.discover_entry_points`).
pub fn discover_entry_points(store: &EstateSnapshot, max_results: usize) -> Value {
    let started = Instant::now();
    let mut entries: Vec<Value> = Vec::new();

    for ent in entities_by_kind(store, "program") {
        let fan_in = reliq_workspace::dependents_of(store, &ent.id).len();
        let fan_out = reliq_workspace::dependencies_of(store, &ent.id).len();
        let score = 5.0 + fan_in as f64 * 0.5 + fan_out as f64 * 0.3
            + if ent.properties.get("is_entry_point").and_then(|v| v.as_bool()).unwrap_or(false) {
                3.0
            } else {
                0.0
            };
        if score > 0.0 {
            entries.push(json!({
                "type": "Program",
                "name": ent.name,
                "program": ent.name,
                "score": score,
                "confidence": (0.5 + score / 20.0).min(0.98),
                "confidence_label": if score > 8.0 { "high" } else { "medium" },
                "reasons": ["Program entity in knowledge graph"],
                "graph_paths": [format!("PROGRAM:{}", ent.name)],
                "source_files": ent.source_files,
            }));
        }
    }

    for ent in entities_by_kind(store, "jcl_job") {
        entries.push(json!({
            "type": "Job",
            "name": ent.name,
            "program": ent.properties.get("program").cloned().unwrap_or(json!("")),
            "score": 8.0,
            "confidence": 0.92,
            "confidence_label": "high",
            "reasons": ["JCL job root"],
            "graph_paths": [format!("JCL:{}", ent.name)],
            "source_files": ent.source_files,
        }));
    }

    entries.sort_by(|a, b| {
        b["score"]
            .as_f64()
            .unwrap_or(0.0)
            .partial_cmp(&a["score"].as_f64().unwrap_or(0.0))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    entries.truncate(max_results);

    json!({
        "intent": "find_entry_points",
        "entry_points": entries,
        "count": entries.len(),
        "processing_time_ms": started.elapsed().as_millis() as u64,
    })
}
