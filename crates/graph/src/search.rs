//! Business logic search — lexical → graph → semantic → regex → rank.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::Instant;

use regex::Regex;
use reliq_workspace::{EstateSnapshot, IndexResult, dependencies_of, dependents_of};
use serde_json::{Value, json};

use crate::scoring::{
    business_score, compute_confidence, confidence_label, simple_semantic_similarity,
};
use crate::semantic_ir::ir_for_query;

fn regex_limits() -> (usize, u64) {
    let h = reliq_config::hardware_limits();
    (h.max_regex_files, h.max_regex_file_bytes)
}

static SYNONYMS: &[(&str, &[&str])] = &[
    (
        "interest",
        &["accrual", "rate", "apr", "finance charge", "mortgage"],
    ),
    ("fee", &["charge", "premium", "commission"]),
    ("eligibility", &["qualify", "eligible", "validation"]),
    ("balance", &["amount", "outstanding"]),
    ("program", &["cbl", "cobol", "module"]),
];

/// Expand a user query into lexical tokens including synonym terms.
pub fn expand_query_terms(query: &str) -> Vec<String> {
    expand_query(query)
}

fn expand_query(query: &str) -> Vec<String> {
    let normalized = query.to_lowercase();
    let token_re = Regex::new(r"[a-z][a-z0-9-]*").unwrap();
    let upper_re = Regex::new(r"\b[A-Z][A-Z0-9_-]{2,}\b").unwrap();
    let mut tokens: HashSet<String> = HashSet::new();
    for m in token_re.find_iter(&normalized) {
        tokens.insert(m.as_str().to_string());
    }
    for m in upper_re.find_iter(query) {
        let raw = m.as_str();
        tokens.insert(raw.to_lowercase());
        tokens.insert(raw.replace('-', "").to_lowercase());
    }
    let mut expanded = tokens.clone();
    for t in tokens {
        for (key, syns) in SYNONYMS {
            if t == *key {
                for s in *syns {
                    expanded.insert((*s).to_string());
                }
            }
        }
    }
    expanded.into_iter().filter(|t| t.len() >= 2).collect()
}

fn lexical_hits(store: &EstateSnapshot, terms: &[String]) -> Vec<(String, Vec<String>)> {
    let mut hits = Vec::new();
    for ent in store.entities.values() {
        if !matches!(
            ent.kind.as_str(),
            "business_rule" | "paragraph" | "program" | "variable" | "copybook" | "jcl_job"
        ) {
            continue;
        }
        let hay = format!("{} {:?}", ent.name, ent.properties).to_lowercase();
        let matched: Vec<String> = terms
            .iter()
            .filter(|t| hay.contains(t.as_str()))
            .cloned()
            .collect();
        if !matched.is_empty() {
            hits.push((ent.id.clone(), matched));
        }
    }
    hits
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

fn candidate_from_entity(
    store: &EstateSnapshot,
    ent: &reliq_workspace::EstateEntity,
    query: &str,
    terms: &[String],
    expanded_ids: &HashSet<String>,
    semantic_evidence: f64,
    stage: &str,
) -> Value {
    let prog = ent
        .properties
        .get("program")
        .and_then(|v| v.as_str())
        .unwrap_or(if ent.kind == "program" { &ent.name } else { "" })
        .to_string();
    let para = if ent.kind == "paragraph" {
        Some(ent.name.clone())
    } else {
        ent.properties
            .get("paragraph")
            .and_then(|v| v.as_str())
            .map(String::from)
    };
    let expr = ent
        .properties
        .get("expression")
        .or_else(|| ent.properties.get("description"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let vars: Vec<String> = ent
        .properties
        .get("variables")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();
    let hay = format!("{} {:?}", ent.name, ent.properties).to_lowercase();
    let matched: Vec<&str> = terms
        .iter()
        .filter(|t| hay.contains(t.as_str()))
        .map(|s| s.as_str())
        .collect();
    let lexical_evidence = if matched.is_empty() {
        0.2
    } else {
        (matched.len() as f64 / terms.len().max(1) as f64).min(1.0)
    };
    let rule_conf = ent
        .properties
        .get("confidence")
        .and_then(|v| v.as_f64())
        .unwrap_or(0.85);
    let score = business_score(
        query,
        &prog,
        para.as_deref(),
        expr,
        &vars,
        semantic_evidence.max(lexical_evidence),
        rule_conf,
        0.0,
        0.5,
        0.0,
    );
    let line = ent.properties.get("line").and_then(|v| v.as_u64());
    let location = if let Some(l) = line {
        format!("{prog}:{l}")
    } else {
        ent.source_files.first().cloned().unwrap_or(prog.clone())
    };
    let evidence = json!([{
        "type": "source",
        "location": location,
        "text": &expr[..expr.len().min(200)],
        "line": line,
        "confidence": ent.properties.get("confidence").and_then(|v| v.as_f64()).unwrap_or(0.9),
    }]);
    let conf = compute_confidence(
        if expr.is_empty() { 0.4 } else { 0.9 },
        if expanded_ids.contains(&ent.id) {
            0.7
        } else {
            0.3
        },
        lexical_evidence,
        semantic_evidence,
    );
    let dep_names: Vec<String> = dependencies_of(store, &ent.id)
        .iter()
        .filter_map(|e| store.entities.get(&e.to_id).map(|t| t.name.clone()))
        .take(8)
        .collect();
    json!({
        "program": prog,
        "paragraph": para,
        "business_rule": if ent.kind == "business_rule" { Some(&ent.name) } else { None },
        "entity_kind": ent.kind,
        "score": score,
        "confidence": conf,
        "confidence_label": confidence_label(conf),
        "evidence": evidence,
        "dependencies": dep_names,
        "graph_paths": [format!("{} -> {}", prog, para.as_deref().unwrap_or(&ent.name))],
        "match_stage": stage,
    })
}

fn semantic_hits(
    store: &EstateSnapshot,
    root: &Path,
    query: &str,
    existing: &HashSet<String>,
    limit: usize,
) -> Vec<(String, f64)> {
    let mut hits = Vec::new();
    for ir in ir_for_query(root, query, limit) {
        let scope = ir.get("scope").cloned().unwrap_or(json!({}));
        let name = scope.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let program = ir
            .get("program")
            .and_then(|v| v.as_str())
            .unwrap_or(name)
            .replace(".CBL", "")
            .replace(".cbl", "");
        let prog_ent = store
            .entities
            .values()
            .find(|e| e.kind == "program" && e.name.to_uppercase() == program.to_uppercase());
        if let Some(ent) = prog_ent {
            if existing.contains(&ent.id) {
                continue;
            }
            let text = format!(
                "{} {} {}",
                name,
                ir.get("business_function")
                    .and_then(|v| v.as_str())
                    .unwrap_or(""),
                ir.get("logic_steps")
                    .and_then(|v| v.as_array())
                    .map(|a| {
                        a.iter()
                            .filter_map(|v| v.as_str())
                            .collect::<Vec<_>>()
                            .join(" ")
                    })
                    .unwrap_or_default()
            );
            let sim = simple_semantic_similarity(query, &text);
            hits.push((ent.id.clone(), sim));
        }
    }
    hits
}

fn regex_hits(
    store: &EstateSnapshot,
    index: &IndexResult,
    root: &Path,
    terms: &[String],
    candidates: &mut HashMap<String, Value>,
    expanded_ids: &HashSet<String>,
    query: &str,
    max_results: usize,
    warnings: &mut Vec<String>,
) {
    if candidates.len() >= max_results {
        return;
    }
    let root_path = PathBuf::from(&index.root);
    let (max_regex_files, max_regex_file_bytes) = regex_limits();
    let mut files_scanned = 0usize;
    for term in terms.iter().take(5) {
        let pattern = regex::escape(term);
        let rx = match Regex::new(&format!("(?i){pattern}")) {
            Ok(r) => r,
            Err(_) => continue,
        };
        let mut match_count = 0usize;
        for entries in index.by_extension.values() {
            for entry in entries {
                if files_scanned >= max_regex_files {
                    break;
                }
                if match_count >= 5 {
                    break;
                }
                let path = root_path.join(&entry.relative_path);
                if !path.is_file() {
                    continue;
                }
                let meta = match std::fs::metadata(&path) {
                    Ok(m) => m,
                    Err(_) => continue,
                };
                if meta.len() > max_regex_file_bytes {
                    continue;
                }
                files_scanned += 1;
                let Ok(text) = std::fs::read_to_string(&path) else {
                    continue;
                };
                for (line_no, line) in text.lines().enumerate() {
                    if rx.is_match(line) {
                        match_count += 1;
                        let stem = path
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("")
                            .to_uppercase();
                        let prog_ent = store.entities.values().find(|e| {
                            e.kind == "program" && e.name.to_uppercase().starts_with(&stem)
                        });
                        if let Some(ent) = prog_ent {
                            if !candidates.contains_key(&ent.id) {
                                candidates.insert(
                                    ent.id.clone(),
                                    candidate_from_entity(
                                        store,
                                        ent,
                                        query,
                                        terms,
                                        expanded_ids,
                                        0.25,
                                        "regex",
                                    ),
                                );
                            }
                        } else {
                            warnings.push(format!(
                                "regex:{term}@{}:{}",
                                entry.relative_path,
                                line_no + 1
                            ));
                        }
                        if match_count >= 5 {
                            break;
                        }
                    }
                }
            }
        }
    }
    let _ = root;
}

/// Staged business logic search with evidence and scores.
pub fn search_business_logic(
    store: &EstateSnapshot,
    query: &str,
    max_results: usize,
    root: Option<&Path>,
    index: Option<&IndexResult>,
) -> Value {
    let started = Instant::now();
    let terms = expand_query(query);
    let mut warnings: Vec<String> = Vec::new();

    let lexical = lexical_hits(store, &terms);
    let seed_ids: Vec<String> = lexical.iter().take(20).map(|(id, _)| id.clone()).collect();
    let expanded_ids = if seed_ids.is_empty() {
        HashSet::new()
    } else {
        graph_expand(store, &seed_ids, 2)
    };

    let mut candidates: HashMap<String, Value> = HashMap::new();

    for (eid, _) in &lexical {
        if let Some(ent) = store.entities.get(eid) {
            candidates.insert(
                eid.clone(),
                candidate_from_entity(store, ent, query, &terms, &expanded_ids, 0.35, "lexical"),
            );
        }
    }

    if let Some(root_path) = root
        && candidates.len() < max_results
    {
        let existing: HashSet<String> = candidates.keys().cloned().collect();
        for (eid, sim) in semantic_hits(store, root_path, query, &existing, max_results) {
            if let Some(ent) = store.entities.get(&eid) {
                candidates.insert(
                    eid,
                    candidate_from_entity(
                        store,
                        ent,
                        query,
                        &terms,
                        &expanded_ids,
                        sim.min(1.0),
                        "semantic",
                    ),
                );
            }
        }
    }

    if let (Some(root_path), Some(idx)) = (root, index)
        && candidates.len() < max_results
    {
        regex_hits(
            store,
            idx,
            root_path,
            &terms,
            &mut candidates,
            &expanded_ids,
            query,
            max_results,
            &mut warnings,
        );
    }

    if candidates.is_empty() {
        warnings.push("No business-rule candidates in KB — build/refresh knowledge base".into());
    }

    let mut ranked: Vec<Value> = candidates.into_values().collect();
    ranked.sort_by(|a, b| {
        b["score"]
            .as_f64()
            .unwrap_or(0.0)
            .partial_cmp(&a["score"].as_f64().unwrap_or(0.0))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    ranked.truncate(max_results);

    let avg_conf = if ranked.is_empty() {
        0.0
    } else {
        ranked
            .iter()
            .map(|r| r["confidence"].as_f64().unwrap_or(0.0))
            .sum::<f64>()
            / ranked.len() as f64
    };

    json!({
        "intent": "search_business_logic",
        "query_normalized": query.to_lowercase().trim(),
        "expanded_terms": terms,
        "results": ranked,
        "confidence": avg_conf,
        "warnings": warnings,
        "processing_time_ms": started.elapsed().as_millis() as u64,
    })
}
