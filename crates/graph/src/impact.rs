use std::collections::{HashMap, VecDeque};
use std::time::Instant;

use reliq_workspace::{dependents_of, entity_id, EstateSnapshot};
use serde_json::{json, Value};

const TRAVERSE_RELS: &[&str] = &[
    "USES_COPYBOOK", "CALLS", "PERFORMS", "READS_TABLE", "WRITES_TABLE",
    "UPDATES_TABLE", "READS_FILE", "WRITES_FILE", "EXECUTES", "INCLUDES",
];

/// Multi-hop impact analysis (mirrors `ir_platform.impact.analyze_impact`).
pub fn analyze_impact(
    store: &EstateSnapshot,
    artifact_type: &str,
    artifact_name: &str,
    radius: usize,
) -> Value {
    let started = Instant::now();
    let eid = entity_id(artifact_type, artifact_name);
    let Some(target) = store.entities.get(&eid) else {
        return json!({
            "intent": "impact_analysis",
            "target": {"artifact_type": artifact_type, "artifact_name": artifact_name},
            "impact_summary": {},
            "affected_artifacts": [],
            "paths": [],
            "warnings": [format!("Entity not found in KB: {eid}")],
            "processing_time_ms": started.elapsed().as_millis() as u64,
        });
    };

    let mut visited: HashMap<String, (usize, String)> = HashMap::from([(eid.clone(), (0, String::new()))]);
    let mut queue: VecDeque<(String, usize, Vec<String>)> =
        VecDeque::from([(eid.clone(), 0, vec![target.name.clone()])]);
    let mut affected: Vec<Value> = Vec::new();
    let mut paths: Vec<Value> = Vec::new();

    while let Some((cur, depth, path)) = queue.pop_front() {
        if depth >= radius {
            continue;
        }
        for edge in dependents_of(store, &cur) {
            if !TRAVERSE_RELS.contains(&edge.rel_type.as_str()) {
                continue;
            }
            let nxt = edge.from_id.clone();
            if visited.contains_key(&nxt) {
                continue;
            }
            let Some(ent) = store.entities.get(&nxt) else {
                continue;
            };
            let new_path = {
                let mut p = path.clone();
                p.push(ent.name.clone());
                p
            };
            visited.insert(nxt.clone(), (depth + 1, edge.rel_type.clone()));
            queue.push_back((nxt.clone(), depth + 1, new_path.clone()));
            affected.push(json!({
                "id": ent.id,
                "kind": ent.kind,
                "name": ent.name,
                "hop": depth + 1,
                "rel_type": edge.rel_type,
            }));
            paths.push(json!({"path": new_path, "rel_type": edge.rel_type}));
        }
    }

    let direct = dependents_of(store, &eid).len();
    json!({
        "intent": "impact_analysis",
        "target": {"artifact_type": artifact_type, "artifact_name": artifact_name, "entity_id": eid},
        "impact_summary": {
            "direct_dependents": direct,
            "total_affected": affected.len(),
            "radius": radius,
            "summary": format!("{} artifacts affected within {radius} hop(s)", affected.len()),
        },
        "affected_artifacts": affected,
        "paths": paths,
        "warnings": [],
        "processing_time_ms": started.elapsed().as_millis() as u64,
    })
}
