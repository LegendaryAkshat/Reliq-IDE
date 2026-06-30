use std::collections::HashSet;
use std::time::Instant;

use reliq_workspace::{entities_by_kind, EstateSnapshot};
use serde_json::{json, Value};

use crate::scoring::{confidence_label, entry_score};

/// Scored entry point discovery (mirrors `ir_platform.entry_points.discover_entry_points`).
pub fn discover_entry_points(store: &EstateSnapshot, max_results: usize) -> Value {
    let started = Instant::now();
    let mut entries: Vec<Value> = Vec::new();

    let mut jcl_roots: HashSet<String> = HashSet::new();
    for ent in store.entities.values() {
        if ent.kind == "jcl_step" {
            if let Some(pgm) = ent
                .properties
                .get("program")
                .or_else(|| ent.properties.get("launcher"))
                .and_then(|v| v.as_str())
            {
                jcl_roots.insert(pgm.to_uppercase());
            }
        }
    }

    for ent in entities_by_kind(store, "program") {
        let (score, reasons) = entry_score(store, &ent.id, &jcl_roots);
        if score > 0.0 {
            let confidence = (0.5 + score / 20.0).min(0.98);
            entries.push(json!({
                "type": "Program",
                "name": ent.name,
                "program": ent.name,
                "score": score,
                "confidence": confidence,
                "confidence_label": confidence_label(confidence),
                "reasons": reasons,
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
