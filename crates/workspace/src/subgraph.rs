use std::collections::{HashMap, HashSet, VecDeque};
use std::path::Path;

use serde_json::{json, Value};

use crate::{store, EstateSnapshot};

fn rel_label(rel_type: &str) -> String {
    match rel_type {
        "USES_COPYBOOK" => "Uses".to_string(),
        "CALLS" => "Calls".to_string(),
        "PERFORMS" => "Performs".to_string(),
        "READS_TABLE" => "Reads".to_string(),
        "WRITES_TABLE" => "Writes".to_string(),
        "UPDATES_TABLE" => "Updates".to_string(),
        "DELETES_TABLE" => "Deletes".to_string(),
        "READS_FILE" => "Reads".to_string(),
        "WRITES_FILE" => "Writes".to_string(),
        "EXECUTES" => "Executes".to_string(),
        "INCLUDES" => "Includes".to_string(),
        _ => rel_type.replace('_', " "),
    }
}

fn kind_group(kind: &str) -> &str {
    match kind {
        "program" | "called_program" => "programs",
        "copybook" => "copybooks",
        "dataset" | "file" | "data_file" => "datasets",
        "jcl_job" | "jcl_step" | "jcl_proc" => "jobs",
        "table" | "sql_include" => "db2",
        _ => kind,
    }
}

fn entity_health(store: &EstateSnapshot, ent_id: &str) -> &'static str {
    let fan_in = store::dependents_of(store, ent_id).len();
    let fan_out = store::dependencies_of(store, ent_id).len();
    if fan_in > 10 || fan_out > 15 {
        "critical"
    } else if fan_in > 5 {
        "warning"
    } else {
        "healthy"
    }
}

/// BFS subgraph extraction (mirrors `estate_engine.subgraph.build_subgraph`).
pub fn build_subgraph(
    store: &EstateSnapshot,
    root: &Path,
    center_kind: &str,
    center_name: &str,
    depth: usize,
    kind_filter: Option<Vec<String>>,
    max_nodes: usize,
) -> Value {
    let Some((center, cid)) = store::resolve_entity(store, center_kind, center_name) else {
        let cid = store::entity_id(center_kind, center_name);
        return json!({
            "error": format!("Entity not found: {cid}"),
            "center": null,
            "nodes": [],
            "edges": [],
            "groups": []
        });
    };

    let max_depth = if depth == 0 { usize::MAX } else { depth.min(4) };
    let max_nodes = max_nodes.clamp(50, 5000);
    let mut visited: HashSet<String> = HashSet::from([cid.clone()]);
    let mut node_ids: HashSet<String> = HashSet::from([cid.clone()]);
    let mut edge_keys: HashSet<(String, String, String)> = HashSet::new();
    let mut collected_edges: Vec<Value> = Vec::new();

    let mut queue: VecDeque<(String, usize)> = VecDeque::from([(cid.clone(), 0)]);
    while let Some((current_id, d)) = queue.pop_front() {
        if node_ids.len() >= max_nodes {
            break;
        }
        if d >= max_depth {
            continue;
        }
        let mut all_edges = store::dependencies_of(store, &current_id);
        let mut dependents = store::dependents_of(store, &current_id);
        all_edges.append(&mut dependents);

        for edge in all_edges {
            let other_id = if edge.from_id == current_id {
                edge.to_id.clone()
            } else {
                edge.from_id.clone()
            };
            let key = (edge.from_id.clone(), edge.to_id.clone(), edge.rel_type.clone());
            if edge_keys.insert(key) {
                collected_edges.push(json!({
                    "from": edge.from_id,
                    "to": edge.to_id,
                    "rel_type": edge.rel_type,
                    "label": rel_label(&edge.rel_type),
                    "source_file": edge.source_file,
                    "line": edge.line,
                }));
            }
            if visited.insert(other_id.clone()) {
                node_ids.insert(other_id.clone());
                queue.push_back((other_id, d + 1));
            }
        }
    }

    let mut nodes: Vec<Value> = Vec::new();
    let mut group_counts: HashMap<String, Value> = HashMap::new();
    let mut visible_group_counts: HashMap<String, i64> = HashMap::new();
    let has_filter = kind_filter.is_some();

    for nid in &node_ids {
        let Some(ent) = store.entities.get(nid) else {
            continue;
        };
        let group = kind_group(&ent.kind).to_string();
        let dep_count =
            store::dependencies_of(store, nid).len() + store::dependents_of(store, nid).len();

        let entry = group_counts.entry(group.clone()).or_insert_with(|| {
            json!({
                "kind": group,
                "count": 0,
                "hidden_count": 0,
                "status": "healthy",
                "items": []
            })
        });
        if let Some(obj) = entry.as_object_mut() {
            if let Some(count) = obj.get_mut("count") {
                *count = json!(count.as_i64().unwrap_or(0) + 1);
            }
            if let Some(items) = obj.get_mut("items") {
                if let Some(arr) = items.as_array_mut() {
                    if arr.len() < 8 {
                        arr.push(json!({
                            "id": ent.id,
                            "name": ent.name,
                            "kind": ent.kind,
                            "health": entity_health(store, nid),
                            "dependency_count": dep_count,
                        }));
                    }
                }
            }
        }
    }

    for nid in &node_ids {
        let Some(ent) = store.entities.get(nid) else {
            continue;
        };
        if let Some(ref filters) = kind_filter {
            if !filters.iter().any(|f| f == &ent.kind) {
                continue;
            }
        }
        let dep_count =
            store::dependencies_of(store, nid).len() + store::dependents_of(store, nid).len();
        let deps_out = store::dependencies_of(store, nid).len();
        let group = kind_group(&ent.kind).to_string();
        *visible_group_counts.entry(group.clone()).or_insert(0) += 1;

        let modified = ent
            .source_files
            .first()
            .and_then(|sf| {
                let p = root.join(sf);
                p.metadata()
                    .ok()
                    .and_then(|m| m.modified().ok())
                    .map(|t| chrono::DateTime::<chrono::Utc>::from(t).to_rfc3339())
            });

        nodes.push(json!({
            "id": ent.id,
            "kind": ent.kind,
            "name": ent.name,
            "health": entity_health(store, nid),
            "dependency_count": dep_count,
            "group": group,
            "source_files": &ent.source_files[..ent.source_files.len().min(3)],
            "modified": modified,
            "is_center": ent.id == cid,
            "depth_from_center": if ent.id == cid { 0 } else { 1 },
            "expandable": deps_out > 0 || !store::dependents_of(store, nid).is_empty(),
            "child_count": deps_out,
        }));
    }

    if has_filter {
        for (group, entry) in group_counts.iter_mut() {
            if let Some(obj) = entry.as_object_mut() {
                let total = obj
                    .get("count")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0);
                let visible = visible_group_counts.get(group).copied().unwrap_or(0);
                obj.insert("hidden_count".to_string(), json!(total - visible));
            }
        }
    }

    let visible_ids: HashSet<String> = nodes
        .iter()
        .filter_map(|n| n.get("id").and_then(|v| v.as_str()).map(String::from))
        .collect();
    if has_filter {
        collected_edges.retain(|e| {
            e.get("from")
                .and_then(|v| v.as_str())
                .map(|id| visible_ids.contains(id))
                .unwrap_or(false)
                && e.get("to")
                    .and_then(|v| v.as_str())
                    .map(|id| visible_ids.contains(id))
                    .unwrap_or(false)
        });
    }

    let center_dep_count =
        store::dependencies_of(store, &cid).len() + store::dependents_of(store, &cid).len();
    let center_modified = center
        .source_files
        .first()
        .and_then(|sf| {
            let p = root.join(sf);
            p.metadata()
                .ok()
                .and_then(|m| m.modified().ok())
                .map(|t| chrono::DateTime::<chrono::Utc>::from(t).to_rfc3339())
        });

    json!({
        "center": {
            "id": center.id,
            "kind": center.kind,
            "name": center.name,
            "health": entity_health(store, &cid),
            "modified": center_modified,
            "dependency_count": center_dep_count,
        },
        "nodes": nodes,
        "edges": collected_edges,
        "groups": group_counts.into_values().collect::<Vec<_>>(),
        "meta": {
            "total_nodes": node_ids.len(),
            "visible_nodes": nodes.len(),
            "filtered": has_filter,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::path::PathBuf;

    fn entity(id: &str, kind: &str, name: &str) -> crate::EstateEntity {
        crate::EstateEntity {
            id: id.to_string(),
            kind: kind.to_string(),
            name: name.to_string(),
            properties: HashMap::new(),
            source_files: vec![],
            line_count: 0,
        }
    }

    fn chain_snapshot() -> EstateSnapshot {
        let mut snap = EstateSnapshot::empty(&PathBuf::from("/tmp"));
        for (id, kind, name) in [
            ("program:A", "program", "A"),
            ("program:B", "program", "B"),
            ("program:C", "program", "C"),
            ("program:D", "program", "D"),
        ] {
            snap.entities.insert(id.to_string(), entity(id, kind, name));
        }
        snap.edges = vec![
            crate::DependencyEdge::new("program:A", "program:B", "CALLS", Path::new("a.cbl")),
            crate::DependencyEdge::new("program:B", "program:C", "CALLS", Path::new("b.cbl")),
            crate::DependencyEdge::new("program:C", "program:D", "CALLS", Path::new("c.cbl")),
        ];
        snap
    }

    #[test]
    fn depth_zero_expands_full_chain() {
        let snap = chain_snapshot();
        let result = build_subgraph(&snap, Path::new("/tmp"), "program", "A", 0, None, 500);
        let total = result
            .get("meta")
            .and_then(|m| m.get("total_nodes"))
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        assert_eq!(total, 4, "depth 0 should traverse entire chain");
    }

    #[test]
    fn depth_one_limits_neighbors() {
        let snap = chain_snapshot();
        let result = build_subgraph(&snap, Path::new("/tmp"), "program", "A", 1, None, 500);
        let total = result
            .get("meta")
            .and_then(|m| m.get("total_nodes"))
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        assert_eq!(total, 2, "depth 1 should include center and immediate neighbor");
    }
}
