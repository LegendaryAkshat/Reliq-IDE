//! Dead code detection — programs never CALLED/EXECUTED and unused copybooks.

use reliq_workspace::{EstateSnapshot, dependents_of, entities_by_kind};
use serde_json::{Value, json};
use std::collections::HashSet;

/// Inverse of entry-point discovery: programs with no CALLS/EXECUTES/INVOKES inbound,
/// and copybooks with no USES_COPYBOOK inbound.
pub fn analyze_dead_code(store: &EstateSnapshot) -> Value {
    let mut called: HashSet<String> = HashSet::new();
    let mut used_copybooks: HashSet<String> = HashSet::new();

    for edge in &store.edges {
        match edge.rel_type.as_str() {
            "CALLS" | "EXECUTES" | "INVOKES" => {
                called.insert(edge.to_id.clone());
            }
            "USES_COPYBOOK" | "INCLUDES" => {
                used_copybooks.insert(edge.to_id.clone());
            }
            _ => {}
        }
    }

    // JCL roots count as "used" for programs they execute
    for ent in store.entities.values() {
        if ent.kind == "jcl_step"
            && let Some(pgm) = ent
                .properties
                .get("program")
                .or_else(|| ent.properties.get("launcher"))
                .and_then(|v| v.as_str())
        {
            called.insert(format!("program:{}", pgm.to_uppercase()));
        }
    }

    let mut unused_programs = Vec::new();
    for ent in entities_by_kind(store, "program") {
        let is_entry = ent
            .properties
            .get("is_entry_point")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if is_entry {
            continue;
        }
        if called.contains(&ent.id) {
            continue;
        }
        // Also skip if any dependent edge exists of call-like type
        let inbound = dependents_of(store, &ent.id);
        let has_caller = inbound.iter().any(|e| {
            matches!(
                e.rel_type.as_str(),
                "CALLS" | "EXECUTES" | "INVOKES" | "IMPLEMENTED_BY"
            )
        });
        if has_caller {
            continue;
        }
        unused_programs.push(json!({
            "type": "program",
            "name": ent.name,
            "id": ent.id,
            "source_files": ent.source_files,
            "reason": "Never CALLED, EXECUTED, or INVOKED",
        }));
    }

    let mut unused_copybooks = Vec::new();
    for ent in entities_by_kind(store, "copybook") {
        if used_copybooks.contains(&ent.id) {
            continue;
        }
        let inbound = dependents_of(store, &ent.id);
        let has_use = inbound.iter().any(|e| {
            matches!(
                e.rel_type.as_str(),
                "USES_COPYBOOK" | "INCLUDES" | "REFERENCES"
            )
        });
        if has_use {
            continue;
        }
        unused_copybooks.push(json!({
            "type": "copybook",
            "name": ent.name,
            "id": ent.id,
            "source_files": ent.source_files,
            "reason": "No USES_COPYBOOK inbound",
        }));
    }

    unused_programs.sort_by(|a, b| {
        a["name"]
            .as_str()
            .unwrap_or("")
            .cmp(b["name"].as_str().unwrap_or(""))
    });
    unused_copybooks.sort_by(|a, b| {
        a["name"]
            .as_str()
            .unwrap_or("")
            .cmp(b["name"].as_str().unwrap_or(""))
    });

    json!({
        "intent": "dead_code",
        "unused_programs": unused_programs,
        "unused_copybooks": unused_copybooks,
        "counts": {
            "unused_programs": unused_programs.len(),
            "unused_copybooks": unused_copybooks.len(),
        },
    })
}
