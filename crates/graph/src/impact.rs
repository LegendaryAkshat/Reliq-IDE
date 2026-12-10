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

const AFFECTED_CAP: usize = 50;
const PATHS_CAP: usize = 20;

fn coverage_fields(
    edges_scanned: usize,
    entities_considered: usize,
    radius: usize,
    truncated: bool,
    total_found: usize,
) -> Value {
    let coverage_note = if truncated {
        format!(
            "Scanned {edges_scanned} edges across {entities_considered} entities within radius {radius}. \
             Showing top {AFFECTED_CAP} of {total_found} affected artifacts — increase radius carefully or narrow the target."
        )
    } else {
        format!(
            "Scanned {edges_scanned} edges across {entities_considered} entities within radius {radius}. \
             Coverage complete for this radius ({total_found} affected)."
        )
    };
    json!({
        "edges_scanned": edges_scanned,
        "entities_considered": entities_considered,
        "radius": radius,
        "truncated": truncated,
        "coverage_note": coverage_note,
    })
}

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
        let mut out = json!({
            "intent": "impact_analysis",
            "target": {"artifact_type": artifact_type, "artifact_name": artifact_name},
            "impact_summary": {},
            "affected_artifacts": [],
            "test_recommendations": [],
            "paths": [],
            "warnings": [format!("Entity not found in KB: {eid}")],
            "processing_time_ms": started.elapsed().as_millis() as u64,
        });
        if let Some(obj) = out.as_object_mut() {
            for (k, v) in coverage_fields(0, 0, radius, false, 0)
                .as_object()
                .into_iter()
                .flatten()
            {
                obj.insert(k.clone(), v.clone());
            }
        }
        return out;
    };

    let direct = dependents_of(store, &eid);
    let mut visited: HashMap<String, (usize, String)> =
        HashMap::from([(eid.clone(), (0, String::new()))]);
    let mut queue: VecDeque<(String, usize, Vec<String>)> =
        VecDeque::from([(eid.clone(), 0, vec![target.name.clone()])]);
    let mut edges_scanned: usize = 0;
    let mut frontier_cut = false;

    while let Some((cur, depth, path)) = queue.pop_front() {
        if depth >= radius {
            let pending = dependents_of(store, &cur);
            edges_scanned += pending.len();
            if pending
                .iter()
                .any(|e| TRAVERSE_RELS.contains(&e.rel_type.as_str()))
            {
                frontier_cut = true;
            }
            continue;
        }
        for edge in dependents_of(store, &cur) {
            edges_scanned += 1;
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

    let entities_considered = visited.len();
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
    let total_found = affected.len();
    let list_truncated = total_found > AFFECTED_CAP || paths.len() > PATHS_CAP;
    let truncated = list_truncated || frontier_cut;
    affected.truncate(AFFECTED_CAP);
    paths.truncate(PATHS_CAP);

    // Regression test scope: unique programs / jobs / copybooks to re-test.
    let mut seen_test = std::collections::HashSet::new();
    let mut test_recommendations: Vec<Value> = Vec::new();
    let push_rec = |recs: &mut Vec<Value>,
                    seen: &mut std::collections::HashSet<String>,
                    kind: &str,
                    name: &str,
                    reason: &str| {
        let key = format!("{kind}:{name}");
        if seen.insert(key) {
            recs.push(json!({
                "kind": kind,
                "name": name,
                "reason": reason,
            }));
        }
    };
    push_rec(
        &mut test_recommendations,
        &mut seen_test,
        artifact_type,
        &artifact_name.to_uppercase(),
        "Changed target — include in regression suite",
    );
    for item in &affected {
        let kind = item.get("type").and_then(|v| v.as_str()).unwrap_or("");
        let name = item.get("name").and_then(|v| v.as_str()).unwrap_or("");
        if name.is_empty() {
            continue;
        }
        match kind {
            "program" | "copybook" | "jcl_job" => {
                let reason = match kind {
                    "program" => "Downstream program impacted",
                    "copybook" => "Shared copybook — retest consumers",
                    "jcl_job" => "Batch job may need re-run validation",
                    _ => "Impacted artifact",
                };
                push_rec(
                    &mut test_recommendations,
                    &mut seen_test,
                    kind,
                    name,
                    reason,
                );
            }
            _ => {}
        }
    }
    test_recommendations.truncate(30);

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

    let mut out = json!({
        "intent": "impact_analysis",
        "target": {"artifact_type": artifact_type, "artifact_name": artifact_name, "entity_id": eid},
        "impact_summary": {
            "programs": by_kind.get("program").copied().unwrap_or(0),
            "paragraphs": by_kind.get("paragraph").copied().unwrap_or(0),
            "jobs": by_kind.get("jcl_job").copied().unwrap_or(0),
            "copybooks": by_kind.get("copybook").copied().unwrap_or(0),
            "tables": by_kind.get("table").copied().unwrap_or(0),
            "rules": by_kind.get("business_rule").copied().unwrap_or(0),
            "total": total_found,
        },
        "affected_artifacts": affected,
        "test_recommendations": test_recommendations,
        "paths": paths,
        "evidence": evidence,
        "warnings": if frontier_cut {
            vec![format!(
                "BFS stopped at radius {radius}; neighbors beyond this hop were not explored."
            )]
        } else {
            vec![]
        },
        "processing_time_ms": started.elapsed().as_millis() as u64,
    });
    if let Some(obj) = out.as_object_mut() {
        for (k, v) in coverage_fields(
            edges_scanned,
            entities_considered,
            radius,
            truncated,
            total_found,
        )
        .as_object()
        .into_iter()
        .flatten()
        {
            obj.insert(k.clone(), v.clone());
        }
    }
    out
}
