//! Cross-job dataset lineage queries over an estate snapshot.

use serde_json::{Value, json};

use crate::{
    DependencyEdge, EstateEntity, EstateSnapshot, dependencies_of, dependents_of, entity_id,
};

const PRODUCE_RELS: &[&str] = &["PRODUCES", "WRITES", "WRITES_FILE"];
const CONSUME_RELS: &[&str] = &["CONSUMES", "READS", "READS_FILE", "USES"];

/// Normalize a DSN for lineage matching (uppercase, collapse `..`, strip member).
pub fn normalize_dsn(dsn: &str) -> String {
    let mut d = dsn.trim().to_uppercase();
    while d.contains("..") {
        d = d.replace("..", ".");
    }
    if let Some(idx) = d.find('(') {
        d.truncate(idx);
    }
    d.trim_matches('.').to_string()
}

fn dataset_entity_ids(store: &EstateSnapshot, dsn: &str) -> Vec<String> {
    let norm = normalize_dsn(dsn);
    let mut ids = Vec::new();
    let canonical = entity_id("dataset", &norm);
    if store.entities.contains_key(&canonical) {
        ids.push(canonical);
    }
    for ent in store.entities.values() {
        if ent.kind != "dataset" {
            continue;
        }
        if normalize_dsn(&ent.name) == norm && !ids.contains(&ent.id) {
            ids.push(ent.id.clone());
        }
    }
    ids
}

fn resolve_job_for_endpoint<'a>(
    store: &'a EstateSnapshot,
    endpoint_id: &str,
) -> Option<&'a EstateEntity> {
    let ent = store.entities.get(endpoint_id)?;
    if ent.kind == "jcl_job" {
        return Some(ent);
    }
    if ent.kind == "jcl_step" {
        if let Some(job_name) = ent.properties.get("job").and_then(|v| v.as_str()) {
            let jid = entity_id("jcl_job", job_name);
            if let Some(job) = store.entities.get(&jid) {
                return Some(job);
            }
        }
        if let Some((job_name, _)) = ent.name.split_once('.') {
            let jid = entity_id("jcl_job", job_name);
            if let Some(job) = store.entities.get(&jid) {
                return Some(job);
            }
        }
        for edge in dependents_of(store, endpoint_id) {
            if edge.rel_type == "CONTAINS"
                && let Some(job) = store.entities.get(&edge.from_id)
                && job.kind == "jcl_job"
            {
                return Some(job);
            }
        }
    }
    None
}

fn jobs_touching_dataset<'a>(
    store: &'a EstateSnapshot,
    dataset_id: &str,
    produce: bool,
) -> Vec<&'a EstateEntity> {
    let rels = if produce { PRODUCE_RELS } else { CONSUME_RELS };
    let mut jobs = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for edge in dependents_of(store, dataset_id) {
        if !rels.contains(&edge.rel_type.as_str()) {
            continue;
        }
        if let Some(job) = resolve_job_for_endpoint(store, &edge.from_id)
            && seen.insert(job.id.clone())
        {
            jobs.push(job);
        }
    }
    for edge in dependents_of(store, dataset_id) {
        if edge.rel_type != "FOUND_IN" {
            continue;
        }
        for dd_edge in dependents_of(store, &edge.from_id) {
            if !rels.contains(&dd_edge.rel_type.as_str()) && dd_edge.rel_type != "USES" {
                continue;
            }
            if let Some(job) = resolve_job_for_endpoint(store, &dd_edge.from_id)
                && seen.insert(job.id.clone())
            {
                jobs.push(job);
            }
        }
    }
    jobs
}

/// Query producers/consumers/jobs for a dataset DSN.
pub fn dataset_lineage(store: &EstateSnapshot, dsn: &str) -> Value {
    let norm = normalize_dsn(dsn);
    let ids = dataset_entity_ids(store, &norm);
    let mut producers = Vec::new();
    let mut consumers = Vec::new();
    let mut seen_p = std::collections::HashSet::new();
    let mut seen_c = std::collections::HashSet::new();

    for did in &ids {
        for job in jobs_touching_dataset(store, did, true) {
            if seen_p.insert(job.id.clone()) {
                producers.push(json!({
                    "id": job.id,
                    "name": job.name,
                    "kind": job.kind,
                    "source_files": job.source_files,
                }));
            }
        }
        for job in jobs_touching_dataset(store, did, false) {
            if seen_c.insert(job.id.clone()) {
                consumers.push(json!({
                    "id": job.id,
                    "name": job.name,
                    "kind": job.kind,
                    "source_files": job.source_files,
                }));
            }
        }
    }

    let mut jobs = producers.clone();
    for c in &consumers {
        let id = c.get("id").and_then(|v| v.as_str()).unwrap_or("");
        if !jobs
            .iter()
            .any(|j| j.get("id").and_then(|v| v.as_str()) == Some(id))
        {
            jobs.push(c.clone());
        }
    }

    json!({
        "dsn": norm,
        "dataset_ids": ids,
        "producers": producers,
        "consumers": consumers,
        "jobs": jobs,
    })
}

/// Emit FEEDS_INTO edges between jobs that produce and consume the same DSN.
pub fn emit_cross_job_lineage_edges(store: &mut EstateSnapshot) -> usize {
    let mut by_dsn: std::collections::HashMap<String, (Vec<String>, Vec<String>)> =
        std::collections::HashMap::new();

    let edges: Vec<DependencyEdge> = store.edges.clone();
    for edge in &edges {
        let Some(target) = store.entities.get(&edge.to_id) else {
            continue;
        };
        if target.kind != "dataset" {
            continue;
        }
        let dsn = normalize_dsn(&target.name);
        if dsn.is_empty() {
            continue;
        }
        let Some(job) = resolve_job_for_endpoint(store, &edge.from_id) else {
            continue;
        };
        let entry = by_dsn.entry(dsn).or_default();
        if PRODUCE_RELS.contains(&edge.rel_type.as_str()) && !entry.0.contains(&job.id) {
            entry.0.push(job.id.clone());
        }
        if CONSUME_RELS.contains(&edge.rel_type.as_str()) && !entry.1.contains(&job.id) {
            entry.1.push(job.id.clone());
        }
    }

    let mut added = 0usize;
    for (dsn, (producers, consumers)) in by_dsn {
        for prod in &producers {
            for cons in &consumers {
                if prod == cons {
                    continue;
                }
                let exists = store.edges.iter().any(|e| {
                    e.from_id == *prod
                        && e.to_id == *cons
                        && e.rel_type == "FEEDS_INTO"
                        && e.properties
                            .get("dsn")
                            .and_then(|v| v.as_str())
                            .map(|s| normalize_dsn(s) == dsn)
                            .unwrap_or(false)
                });
                if exists {
                    continue;
                }
                let mut props = std::collections::HashMap::new();
                props.insert("dsn".into(), json!(dsn));
                store.edges.push(DependencyEdge {
                    from_id: prod.clone(),
                    to_id: cons.clone(),
                    rel_type: "FEEDS_INTO".into(),
                    source_file: String::new(),
                    line: None,
                    properties: props,
                    user_asserted: false,
                });
                added += 1;
            }
        }
    }
    added
}

/// Jobs that EXECUTES a given program.
pub fn jobs_for_program<'a>(
    store: &'a EstateSnapshot,
    program_name: &str,
) -> Vec<&'a EstateEntity> {
    let pid = entity_id("program", program_name);
    let mut jobs = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for edge in dependents_of(store, &pid) {
        if edge.rel_type != "EXECUTES" {
            continue;
        }
        if let Some(job) = resolve_job_for_endpoint(store, &edge.from_id)
            && seen.insert(job.id.clone())
        {
            jobs.push(job);
        } else if let Some(ent) = store.entities.get(&edge.from_id)
            && ent.kind == "jcl_job"
            && seen.insert(ent.id.clone())
        {
            jobs.push(ent);
        }
    }
    let _ = dependencies_of(store, &pid);
    jobs
}
