use std::collections::{HashMap, HashSet, VecDeque};
use std::path::Path;

use serde_json::{Value, json};

use crate::{EstateSnapshot, store};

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

fn edge_json(edge: &crate::DependencyEdge) -> Value {
    let source_method = edge
        .properties
        .get("source_method")
        .and_then(|v| v.as_str())
        .unwrap_or(if edge.user_asserted {
            "user_asserted"
        } else {
            "parser"
        });
    let confidence = edge
        .properties
        .get("confidence")
        .cloned()
        .unwrap_or_else(|| json!(1.0));
    let provenance = if source_method.contains("infer") || source_method.contains("rule_extractor")
    {
        "INFERRED"
    } else if edge.user_asserted {
        "USER_ASSERTED"
    } else {
        "EXTRACTED"
    };
    json!({
        "from": edge.from_id,
        "to": edge.to_id,
        "rel_type": edge.rel_type,
        "label": rel_label(&edge.rel_type),
        "source_file": edge.source_file,
        "line": edge.line,
        "source_method": source_method,
        "confidence": confidence,
        "provenance": provenance,
        "user_asserted": edge.user_asserted,
    })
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
            let key = (
                edge.from_id.clone(),
                edge.to_id.clone(),
                edge.rel_type.clone(),
            );
            if edge_keys.insert(key) {
                collected_edges.push(edge_json(edge));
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
            if let Some(items) = obj.get_mut("items")
                && let Some(arr) = items.as_array_mut()
                && arr.len() < 8
            {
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

    for nid in &node_ids {
        let Some(ent) = store.entities.get(nid) else {
            continue;
        };
        if let Some(ref filters) = kind_filter
            && !filters.iter().any(|f| f == &ent.kind)
        {
            continue;
        }
        let dep_count =
            store::dependencies_of(store, nid).len() + store::dependents_of(store, nid).len();
        let deps_out = store::dependencies_of(store, nid).len();
        let group = kind_group(&ent.kind).to_string();
        *visible_group_counts.entry(group.clone()).or_insert(0) += 1;

        let modified = ent.source_files.first().and_then(|sf| {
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
                let total = obj.get("count").and_then(|v| v.as_i64()).unwrap_or(0);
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
    let center_modified = center.source_files.first().and_then(|sf| {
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

fn edge_allowed_for_projection(rel_type: &str, projection: &str) -> bool {
    match projection {
        "expert" => matches!(
            rel_type,
            "CALLS"
                | "EXECUTES"
                | "USES_COPYBOOK"
                | "PERFORMS"
                | "READS_FILE"
                | "WRITES_FILE"
                | "READS_TABLE"
                | "WRITES_TABLE"
                | "UPDATES_TABLE"
                | "DELETES_TABLE"
                | "INCLUDES"
                | "FEEDS_INTO"
        ),
        "io" => matches!(
            rel_type,
            "CALLS"
                | "EXECUTES"
                | "USES_COPYBOOK"
                | "PERFORMS"
                | "READS_FILE"
                | "WRITES_FILE"
                | "READS_TABLE"
                | "WRITES_TABLE"
                | "UPDATES_TABLE"
                | "DELETES_TABLE"
        ),
        _ => matches!(
            rel_type,
            "CALLS" | "EXECUTES" | "USES_COPYBOOK" | "PERFORMS"
        ),
    }
}

fn edge_priority(rel_type: &str) -> f64 {
    match rel_type {
        "CALLS" | "EXECUTES" => 1.0,
        "USES_COPYBOOK" | "PERFORMS" => 0.75,
        "READS_TABLE" | "WRITES_TABLE" | "UPDATES_TABLE" | "DELETES_TABLE" => 0.5,
        "READS_FILE" | "WRITES_FILE" => 0.45,
        "INCLUDES" => 0.35,
        _ => 0.2,
    }
}

fn entry_reachable_within(
    store: &EstateSnapshot,
    entry_ids: &HashSet<String>,
    projection: &str,
    max_hops: usize,
) -> HashSet<String> {
    let mut reachable = entry_ids.clone();
    let mut frontier: Vec<String> = entry_ids.iter().cloned().collect();
    for _ in 0..max_hops {
        let mut next = Vec::new();
        for current_id in frontier {
            let mut edges = store::dependencies_of(store, &current_id);
            let mut dependents = store::dependents_of(store, &current_id);
            edges.append(&mut dependents);
            for edge in edges {
                if !edge_allowed_for_projection(&edge.rel_type, projection) {
                    continue;
                }
                let other = if edge.from_id == current_id {
                    edge.to_id.clone()
                } else {
                    edge.from_id.clone()
                };
                if reachable.insert(other.clone()) {
                    next.push(other);
                }
            }
        }
        if next.is_empty() {
            break;
        }
        frontier = next;
    }
    reachable
}

fn kind_allowed(kind: &str, kind_filter: Option<&[String]>) -> bool {
    kind_filter.is_none_or(|filters| filters.iter().any(|f| f == kind))
}

fn rank_neighbor_score(
    store: &EstateSnapshot,
    candidate_id: &str,
    rel_type: &str,
    entry_reachable: &HashSet<String>,
    pinned_ids: &HashSet<String>,
) -> f64 {
    let fan_in = store::dependents_of(store, candidate_id).len();
    let fan_out = store::dependencies_of(store, candidate_id).len();
    let centrality = ((fan_in + fan_out) as f64 / 20.0).min(1.0) * 0.4;
    let edge_score = edge_priority(rel_type) * 0.3;
    let entry_score = if entry_reachable.contains(candidate_id) {
        0.2
    } else {
        0.0
    };
    let pinned_score = if pinned_ids.contains(candidate_id) {
        0.1
    } else {
        0.0
    };
    centrality + edge_score + entry_score + pinned_score
}

fn hidden_neighbor_count(
    store: &EstateSnapshot,
    node_id: &str,
    visible_ids: &HashSet<String>,
    projection: &str,
    kind_filter: Option<&[String]>,
) -> usize {
    let mut hidden = HashSet::new();
    let mut edges = store::dependencies_of(store, node_id);
    let mut dependents = store::dependents_of(store, node_id);
    edges.append(&mut dependents);
    for edge in edges {
        if !edge_allowed_for_projection(&edge.rel_type, projection) {
            continue;
        }
        let other_id = if edge.from_id == node_id {
            edge.to_id.clone()
        } else {
            edge.from_id.clone()
        };
        if visible_ids.contains(&other_id) {
            continue;
        }
        let Some(ent) = store.entities.get(&other_id) else {
            continue;
        };
        if !kind_allowed(&ent.kind, kind_filter) {
            continue;
        }
        hidden.insert(other_id);
    }
    hidden.len()
}

fn collect_ranked_candidates(
    store: &EstateSnapshot,
    roots: &[String],
    visible_ids: &HashSet<String>,
    projection: &str,
    kind_filter: Option<&[String]>,
    entry_reachable: &HashSet<String>,
    pinned_ids: &HashSet<String>,
) -> Vec<(String, f64, crate::DependencyEdge)> {
    let mut best: HashMap<String, (f64, crate::DependencyEdge)> = HashMap::new();
    for root_id in roots {
        let mut edges = store::dependencies_of(store, root_id);
        let mut dependents = store::dependents_of(store, root_id);
        edges.append(&mut dependents);
        for edge in edges {
            if !edge_allowed_for_projection(&edge.rel_type, projection) {
                continue;
            }
            let other_id = if edge.from_id == *root_id {
                edge.to_id.clone()
            } else {
                edge.from_id.clone()
            };
            if visible_ids.contains(&other_id) {
                continue;
            }
            let Some(ent) = store.entities.get(&other_id) else {
                continue;
            };
            if !kind_allowed(&ent.kind, kind_filter) {
                continue;
            }
            let score = rank_neighbor_score(
                store,
                &other_id,
                &edge.rel_type,
                entry_reachable,
                pinned_ids,
            );
            best.entry(other_id.clone())
                .and_modify(|(s, e)| {
                    if score > *s {
                        *s = score;
                        *e = edge.clone();
                    }
                })
                .or_insert((score, edge.clone()));
        }
    }
    let mut ranked: Vec<(String, f64, crate::DependencyEdge)> = best
        .into_iter()
        .map(|(id, (score, edge))| (id, score, edge))
        .collect();
    ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    ranked
}

fn build_node_json(
    store: &EstateSnapshot,
    root: &Path,
    nid: &str,
    focus_id: &str,
    visible_ids: &HashSet<String>,
    projection: &str,
    kind_filter: Option<&[String]>,
) -> Option<Value> {
    let ent = store.entities.get(nid)?;
    if !kind_allowed(&ent.kind, kind_filter) {
        return None;
    }
    let dep_count =
        store::dependencies_of(store, nid).len() + store::dependents_of(store, nid).len();
    let hidden = hidden_neighbor_count(store, nid, visible_ids, projection, kind_filter);
    let group = kind_group(&ent.kind).to_string();
    let modified = ent.source_files.first().and_then(|sf| {
        let p = root.join(sf);
        p.metadata()
            .ok()
            .and_then(|m| m.modified().ok())
            .map(|t| chrono::DateTime::<chrono::Utc>::from(t).to_rfc3339())
    });
    Some(json!({
        "id": ent.id,
        "kind": ent.kind,
        "name": ent.name,
        "health": entity_health(store, nid),
        "dependency_count": dep_count,
        "group": group,
        "source_files": &ent.source_files[..ent.source_files.len().min(3)],
        "modified": modified,
        "is_center": ent.id == focus_id,
        "depth_from_center": if ent.id == focus_id { 0 } else { 1 },
        "expandable": hidden > 0,
        "child_count": hidden,
        "hidden_neighbor_count": hidden,
    }))
}

/// Ranked neighbor expansion for progressive graph loading (seed / local / global).
pub fn build_ranked_neighbors(
    store: &EstateSnapshot,
    root: &Path,
    center_kind: &str,
    center_name: &str,
    expand_mode: &str,
    visible_ids: &HashSet<String>,
    expand_from: Option<&str>,
    projection: &str,
    budget: usize,
    kind_filter: Option<Vec<String>>,
    pinned_ids: &HashSet<String>,
    entry_ids: &HashSet<String>,
) -> Value {
    let Some((center, focus_id)) = store::resolve_entity(store, center_kind, center_name) else {
        let cid = store::entity_id(center_kind, center_name);
        return json!({
            "error": format!("Entity not found: {cid}"),
            "center": null,
            "nodes": [],
            "edges": [],
            "groups": []
        });
    };

    let budget = if budget == 0 { 12 } else { budget.clamp(8, 20) };
    let kind_filter_ref = kind_filter.as_deref();
    let entry_reachable = entry_reachable_within(store, entry_ids, projection, 2);

    let roots: Vec<String> = match expand_mode {
        "global" if !visible_ids.is_empty() => visible_ids.iter().cloned().collect(),
        "expand" => vec![
            expand_from
                .map(String::from)
                .unwrap_or_else(|| focus_id.clone()),
        ],
        _ => vec![focus_id.clone()],
    };

    let base_visible: HashSet<String> = if expand_mode == "seed" && visible_ids.is_empty() {
        HashSet::from([focus_id.clone()])
    } else if visible_ids.is_empty() {
        HashSet::from([focus_id.clone()])
    } else {
        visible_ids.clone()
    };

    let ranked = collect_ranked_candidates(
        store,
        &roots,
        &base_visible,
        projection,
        kind_filter_ref,
        &entry_reachable,
        pinned_ids,
    );

    let mut new_visible = base_visible.clone();
    for (id, _, _) in ranked.iter().take(budget) {
        new_visible.insert(id.clone());
    }

    let mut collected_edges: Vec<Value> = Vec::new();
    let mut edge_keys: HashSet<(String, String, String)> = HashSet::new();
    for nid in &new_visible {
        let mut edges = store::dependencies_of(store, nid);
        let mut dependents = store::dependents_of(store, nid);
        edges.append(&mut dependents);
        for edge in edges {
            if !edge_allowed_for_projection(&edge.rel_type, projection) {
                continue;
            }
            let other = if edge.from_id == *nid {
                &edge.to_id
            } else {
                &edge.from_id
            };
            if !new_visible.contains(other) || !new_visible.contains(nid) {
                continue;
            }
            let key = (
                edge.from_id.clone(),
                edge.to_id.clone(),
                edge.rel_type.clone(),
            );
            if edge_keys.insert(key) {
                collected_edges.push(edge_json(edge));
            }
        }
    }

    let mut nodes: Vec<Value> = Vec::new();
    let mut group_counts: HashMap<String, Value> = HashMap::new();
    for nid in &new_visible {
        let Some(node) = build_node_json(
            store,
            root,
            nid,
            &focus_id,
            &new_visible,
            projection,
            kind_filter_ref,
        ) else {
            continue;
        };
        if let Some(kind) = node.get("kind").and_then(|v| v.as_str()) {
            let group = kind_group(kind).to_string();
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
                if let Some(items) = obj.get_mut("items")
                    && let Some(arr) = items.as_array_mut()
                    && arr.len() < 8
                {
                    arr.push(node.clone());
                }
            }
        }
        nodes.push(node);
    }

    let center_dep_count = store::dependencies_of(store, &focus_id).len()
        + store::dependents_of(store, &focus_id).len();
    let center_modified = center.source_files.first().and_then(|sf| {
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
            "health": entity_health(store, &focus_id),
            "modified": center_modified,
            "dependency_count": center_dep_count,
        },
        "nodes": nodes,
        "edges": collected_edges,
        "groups": group_counts.into_values().collect::<Vec<_>>(),
        "meta": {
            "total_nodes": new_visible.len(),
            "visible_nodes": nodes.len(),
            "filtered": kind_filter.is_some(),
            "expand_mode": expand_mode,
            "added_nodes": ranked.len().min(budget),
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
        assert_eq!(
            total, 2,
            "depth 1 should include center and immediate neighbor"
        );
    }

    fn hub_snapshot() -> EstateSnapshot {
        let mut snap = EstateSnapshot::empty(&PathBuf::from("/tmp"));
        snap.entities.insert(
            "program:HUB".to_string(),
            entity("program:HUB", "program", "HUB"),
        );
        for i in 1..=10 {
            let id = format!("program:N{i}");
            snap.entities
                .insert(id.clone(), entity(&id, "program", &format!("N{i}")));
            snap.edges.push(crate::DependencyEdge::new(
                "program:HUB",
                &id,
                "CALLS",
                Path::new("hub.cbl"),
            ));
        }
        snap.entities.insert(
            "copybook:C1".to_string(),
            entity("copybook:C1", "copybook", "C1"),
        );
        snap.edges.push(crate::DependencyEdge::new(
            "program:HUB",
            "copybook:C1",
            "USES_COPYBOOK",
            Path::new("hub.cbl"),
        ));
        snap
    }

    #[test]
    fn ranked_seed_respects_budget() {
        let snap = hub_snapshot();
        let result = build_ranked_neighbors(
            &snap,
            Path::new("/tmp"),
            "program",
            "HUB",
            "seed",
            &HashSet::new(),
            None,
            "guide",
            8,
            None,
            &HashSet::new(),
            &HashSet::from(["program:HUB".to_string()]),
        );
        let nodes = result.get("nodes").and_then(|v| v.as_array()).unwrap();
        assert!(
            nodes.len() <= 9,
            "seed budget 8 + focus = at most 9 nodes, got {}",
            nodes.len()
        );
    }

    #[test]
    fn ranked_seed_sets_hidden_neighbor_count() {
        let snap = hub_snapshot();
        let result = build_ranked_neighbors(
            &snap,
            Path::new("/tmp"),
            "program",
            "HUB",
            "seed",
            &HashSet::new(),
            None,
            "guide",
            8,
            None,
            &HashSet::new(),
            &HashSet::from(["program:HUB".to_string()]),
        );
        let hub = result
            .get("nodes")
            .and_then(|v| v.as_array())
            .and_then(|arr| {
                arr.iter()
                    .find(|n| n.get("name").and_then(|v| v.as_str()) == Some("HUB"))
            });
        let hidden = hub
            .and_then(|n| n.get("hidden_neighbor_count"))
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        assert!(
            hidden >= 3,
            "hub should report hidden neighbors after partial expand, got {hidden}"
        );
    }

    #[test]
    fn guide_projection_filters_dataset_edges() {
        let mut snap = hub_snapshot();
        snap.entities.insert(
            "dataset:D1".to_string(),
            entity("dataset:D1", "dataset", "D1"),
        );
        snap.edges.push(crate::DependencyEdge::new(
            "program:HUB",
            "dataset:D1",
            "READS_FILE",
            Path::new("hub.cbl"),
        ));
        let result = build_ranked_neighbors(
            &snap,
            Path::new("/tmp"),
            "program",
            "HUB",
            "seed",
            &HashSet::new(),
            None,
            "guide",
            12,
            None,
            &HashSet::new(),
            &HashSet::new(),
        );
        let has_dataset = result
            .get("nodes")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .any(|n| n.get("kind").and_then(|v| v.as_str()) == Some("dataset"))
            })
            .unwrap_or(false);
        assert!(
            !has_dataset,
            "guide projection should not include dataset neighbors"
        );
    }
}
