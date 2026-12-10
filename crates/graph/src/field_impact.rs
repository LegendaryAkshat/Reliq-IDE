//! Field-level impact: programs using a copybook field → multi-hop impact BFS.

use reliq_workspace::{EstateSnapshot, dependents_of, entity_id};
use serde_json::{Value, json};

use crate::impact::analyze_impact;

/// Given a copybook + field name, find programs that USES_COPYBOOK that copybook
/// and aggregate impact analysis for each (radius hops).
pub fn analyze_field_impact(
    store: &EstateSnapshot,
    copybook: &str,
    field: &str,
    radius: usize,
) -> Value {
    let cid = entity_id("copybook", copybook);
    let field_upper = field.trim().to_uppercase();
    let mut program_names: Vec<String> = Vec::new();
    let mut seen = std::collections::HashSet::new();

    for edge in dependents_of(store, &cid) {
        if edge.rel_type != "USES_COPYBOOK" {
            continue;
        }
        let Some(ent) = store.entities.get(&edge.from_id) else {
            continue;
        };
        if ent.kind != "program" {
            continue;
        }
        if seen.insert(ent.name.clone()) {
            program_names.push(ent.name.clone());
        }
    }

    // Also match field mentions in entity properties (lightweight heuristic).
    if !field_upper.is_empty() {
        for ent in store.entities.values() {
            if ent.kind != "program" {
                continue;
            }
            let uses = dependents_of(store, &cid)
                .iter()
                .any(|e| e.from_id == ent.id && e.rel_type == "USES_COPYBOOK");
            if !uses {
                continue;
            }
            let props = serde_json::to_string(&ent.properties).unwrap_or_default();
            if props.to_uppercase().contains(&field_upper) && seen.insert(ent.name.clone()) {
                program_names.push(ent.name.clone());
            }
        }
    }

    let mut program_impacts = Vec::new();
    let mut all_affected: Vec<Value> = Vec::new();
    let mut seen_affected = std::collections::HashSet::new();
    let mut edges_scanned: usize = 0;
    let mut entities_considered: usize = 0;
    let mut any_truncated = false;

    for pname in &program_names {
        let impact = analyze_impact(store, "program", pname, radius);
        edges_scanned += impact
            .get("edges_scanned")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as usize;
        entities_considered += impact
            .get("entities_considered")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as usize;
        if impact
            .get("truncated")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            any_truncated = true;
        }
        if let Some(arr) = impact.get("affected_artifacts").and_then(|v| v.as_array()) {
            for a in arr {
                let key = format!(
                    "{}:{}",
                    a.get("type").and_then(|v| v.as_str()).unwrap_or(""),
                    a.get("name").and_then(|v| v.as_str()).unwrap_or("")
                );
                if seen_affected.insert(key) {
                    all_affected.push(a.clone());
                }
            }
        }
        program_impacts.push(json!({
            "program": pname,
            "impact_summary": impact.get("impact_summary").cloned().unwrap_or(json!({})),
            "affected_count": impact
                .get("affected_artifacts")
                .and_then(|v| v.as_array())
                .map(|a| a.len())
                .unwrap_or(0),
        }));
    }

    all_affected.sort_by(|a, b| {
        b["impact_score"]
            .as_f64()
            .unwrap_or(0.0)
            .partial_cmp(&a["impact_score"].as_f64().unwrap_or(0.0))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let total_found = all_affected.len();
    let list_truncated = total_found > 50;
    let truncated = any_truncated || list_truncated;
    all_affected.truncate(50);
    let coverage_note = if truncated {
        format!(
            "Field impact across {} program(s): scanned {edges_scanned} edges, \
             {entities_considered} entity visits, radius {radius}. Showing top 50 of {total_found}.",
            program_names.len()
        )
    } else {
        format!(
            "Field impact across {} program(s): scanned {edges_scanned} edges, \
             {entities_considered} entity visits, radius {radius} ({total_found} affected).",
            program_names.len()
        )
    };

    json!({
        "intent": "field_impact",
        "target": {
            "copybook": copybook.trim().to_uppercase(),
            "field": field_upper,
            "copybook_id": cid,
        },
        "programs_using_copybook": program_names,
        "program_impacts": program_impacts,
        "affected_artifacts": all_affected,
        "radius": radius,
        "edges_scanned": edges_scanned,
        "entities_considered": entities_considered,
        "truncated": truncated,
        "coverage_note": coverage_note,
        "warnings": if program_names.is_empty() {
            vec![format!(
                "No programs found using copybook {}",
                copybook.trim().to_uppercase()
            )]
        } else {
            vec![]
        },
    })
}
