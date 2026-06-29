use std::collections::{HashMap, HashSet};
use std::time::Instant;

use reliq_workspace::{dependencies_of, dependents_of, EstateSnapshot};
use serde_json::{json, Value};

fn expand_query(query: &str) -> Vec<String> {
    let synonyms: HashMap<&str, Vec<&str>> = [
        ("interest", vec!["accrual", "rate", "apr"]),
        ("fee", vec!["charge", "premium"]),
        ("balance", vec!["amount", "outstanding"]),
    ]
    .into_iter()
    .collect();

    let mut terms: HashSet<String> = HashSet::new();
    for token in query.to_lowercase().split(|c: char| !c.is_alphanumeric() && c != '-') {
        if token.len() > 1 {
            terms.insert(token.to_string());
            if let Some(syns) = synonyms.get(token) {
                for s in syns {
                    terms.insert((*s).to_string());
                }
            }
        }
    }
    terms.into_iter().collect()
}

fn graph_expand(store: &EstateSnapshot, seed_ids: &[String], max_hops: usize) -> HashSet<String> {
    let mut seen: HashSet<String> = seed_ids.iter().cloned().collect();
    let mut frontier = seed_ids.to_vec();
    for _ in 0..max_hops {
        let mut next = Vec::new();
        for eid in &frontier {
            let mut edges = dependencies_of(store, eid);
            let mut deps = dependents_of(store, eid);
            edges.append(&mut deps);
            for edge in edges {
                let oid = if edge.from_id == *eid {
                    edge.to_id.clone()
                } else {
                    edge.from_id.clone()
                };
                if seen.insert(oid.clone()) {
                    next.push(oid);
                }
            }
        }
        frontier = next;
        if frontier.is_empty() {
            break;
        }
    }
    seen
}

/// Staged business logic search (mirrors `ir_platform.search.search_business_logic`).
pub fn search_business_logic(
    store: &EstateSnapshot,
    query: &str,
    max_results: usize,
) -> Value {
    let started = Instant::now();
    let terms = expand_query(query);
    let mut results: Vec<Value> = Vec::new();

    for ent in store.entities.values() {
        if !matches!(ent.kind.as_str(), "program" | "copybook" | "table" | "paragraph") {
            continue;
        }
        let hay = format!("{} {:?}", ent.name, ent.properties).to_lowercase();
        let matched: Vec<&str> = terms.iter().filter(|t| hay.contains(t.as_str())).map(|s| s.as_str()).collect();
        if !matched.is_empty() {
            results.push(json!({
                "entity_id": ent.id,
                "kind": ent.kind,
                "name": ent.name,
                "score": matched.len() as f64 * 2.0,
                "matched_terms": matched,
                "source_files": ent.source_files,
            }));
        }
    }

    results.sort_by(|a, b| {
        b["score"]
            .as_f64()
            .unwrap_or(0.0)
            .partial_cmp(&a["score"].as_f64().unwrap_or(0.0))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    results.truncate(max_results);

    let seed_ids: Vec<String> = results
        .iter()
        .filter_map(|r| r.get("entity_id").and_then(|v| v.as_str()).map(String::from))
        .take(20)
        .collect();
    let expanded = graph_expand(store, &seed_ids, 2);

    json!({
        "intent": "search_business_logic",
        "results": results,
        "expanded_terms": terms,
        "query_normalized": query.to_lowercase(),
        "graph_expanded_count": expanded.len(),
        "warnings": [],
        "processing_time_ms": started.elapsed().as_millis() as u64,
    })
}
