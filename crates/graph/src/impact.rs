use std::collections::{HashMap, VecDeque};
use std::time::Instant;

use reliq_workspace::{EstateSnapshot, dependencies_of, dependents_of, entity_id};
use serde_json::{Value, json};

use crate::scoring::{confidence_label, impact_score};

const TRAVERSE_RELS: &[&str] = &[
    "USES_COPYBOOK",
    "CALLS",
    "PERFORMS",
    "READS_TABLE",
    "WRITES_TABLE",
    "UPDATES_TABLE",
    "READS_FILE",
    "WRITES_FILE",
    "EXECUTES",
    "INVOKES",
    "IMPLEMENTED_BY",
    "DERIVED_FROM",
    "CONTAINS",
    "CICS",
    "INCLUDES",
];

/// Multi-hop impact analysis with scoring (mirrors `ir_platform.impact.analyze_impact`).
pub fn analyze_impact(
    store: &EstateSnapshot,
    artifact_type: &str,
    artifact_name: &str,
    radius: usize,
) -> Value {
    let started = Instant::now();
    let kind = artifact_type.to_lowercase();
    let eid = entity_id(&kind, artifact_name.trim());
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

    let direct = dependents_of(store, &eid);
    let mut visited: HashMap<String, (usize, String)> =
        HashMap::from([(eid.clone(), (0, String::new()))]);
    let mut queue: VecDeque<(String, usize, Vec<String>)> =
        VecDeque::from([(eid.clone(), 0, vec![target.name.clone()])]);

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
            let mut new_path = path.clone();
            new_path.push(ent.name.clone());
            visited.insert(nxt.clone(), (depth + 1, edge.rel_type.clone()));
            queue.push_back((nxt, depth + 1, new_path));
        }
    }

    let mut by_kind: HashMap<String, usize> = HashMap::new();
    let mut affected: Vec<Value> = Vec::new();
    let mut paths: Vec<String> = Vec::new();

    for (nid, (depth, rel)) in &visited {
        if *nid == eid {
            continue;
        }
        let Some(ent) = store.entities.get(nid) else {
            continue;
        };
        *by_kind.entry(ent.kind.clone()).or_default() += 1;
        let direct_use = if *depth == 1 { 1.0 } else { 0.0 };
        let downstream = dependents_of(store, nid).len();
        let jobs = dependents_of(store, nid)
            .iter()
            .filter(|e| {
                store
                    .entities
                    .get(&e.from_id)
                    .is_some_and(|t| t.kind == "jcl_job")
            })
            .count();
        let rules = dependencies_of(store, nid)
            .iter()
            .filter(|e| {
                store
                    .entities
                    .get(&e.to_id)
                    .is_some_and(|t| t.kind == "business_rule")
            })
            .count();
        let score = impact_score(
            direct_use,
            if ent.kind == "program" { downstream } else { 0 },
            jobs,
            rules,
            0,
            0,
        );
        let confidence = (0.6 + score * 0.4).min(0.98);
        let reason = if *depth == 1 {
            "Direct usage".to_string()
        } else {
            format!("Indirect (hop {depth}, via {rel})")
        };
        affected.push(json!({
            "type": ent.kind,
            "name": ent.name,
            "impact_score": score,
            "confidence": confidence,
            "confidence_label": confidence_label(confidence),
            "reason": reason,
            "depth": depth,
            "source_files": ent.source_files.iter().take(2).collect::<Vec<_>>(),
        }));
        paths.push(format!("{} -> {}", artifact_name.to_uppercase(), ent.name));
    }

    affected.sort_by(|a, b| {
        b["impact_score"]
            .as_f64()
            .unwrap_or(0.0)
            .partial_cmp(&a["impact_score"].as_f64().unwrap_or(0.0))
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| {
                a["depth"]
                    .as_u64()
                    .unwrap_or(0)
                    .cmp(&b["depth"].as_u64().unwrap_or(0))
            })
    });
    affected.truncate(50);
    paths.truncate(20);

    let evidence: Vec<Value> = direct
        .iter()
        .take(10)
        .map(|e| {
            let from_name = store
                .entities
                .get(&e.from_id)
                .map(|t| t.name.as_str())
                .unwrap_or(&e.from_id);
            json!({
                "type": "graph",
                "location": &e.source_file,
                "text": format!("{} from {}", e.rel_type, from_name),
                "line": e.line,
                "confidence": 0.95,
            })
        })
        .collect();

    json!({
        "intent": "impact_analysis",
        "target": {"artifact_type": artifact_type, "artifact_name": artifact_name, "entity_id": eid},
        "impact_summary": {
            "programs": by_kind.get("program").copied().unwrap_or(0),
            "paragraphs": by_kind.get("paragraph").copied().unwrap_or(0),
            "jobs": by_kind.get("jcl_job").copied().unwrap_or(0),
            "copybooks": by_kind.get("copybook").copied().unwrap_or(0),
            "tables": by_kind.get("table").copied().unwrap_or(0),
            "rules": by_kind.get("business_rule").copied().unwrap_or(0),
            "total": affected.len(),
        },
        "affected_artifacts": affected,
        "paths": paths,
        "evidence": evidence,
        "warnings": [],
        "processing_time_ms": started.elapsed().as_millis() as u64,
    })
}
