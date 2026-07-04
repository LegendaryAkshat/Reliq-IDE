//! Optional Neo4j live graph queries for RAG — mirrors Python `GraphRetriever._query_neo4j`.

use std::collections::{HashMap, HashSet};

use base64::{Engine, engine::general_purpose::STANDARD as B64};
use serde_json::{Value, json};

use crate::config::get_neo4j_config;
use crate::graph_retriever::GraphContext;

fn bolt_to_http(uri: &str) -> Option<String> {
    let uri = uri.trim();
    if uri.starts_with("http://") || uri.starts_with("https://") {
        return Some(uri.trim_end_matches('/').to_string());
    }
    if let Some(rest) = uri.strip_prefix("bolt://") {
        let host = rest.split(':').next()?.trim();
        if host.is_empty() {
            return None;
        }
        return Some(format!("http://{host}:7474"));
    }
    if let Some(rest) = uri.strip_prefix("neo4j://") {
        let host = rest.split(':').next()?.trim();
        if host.is_empty() {
            return None;
        }
        return Some(format!("http://{host}:7474"));
    }
    None
}

fn tokenize(question: &str) -> Vec<String> {
    let rx = regex::Regex::new(r"[A-Za-z][A-Za-z0-9_-]{2,}").unwrap();
    let skip = [
        "WHAT", "WHICH", "WHERE", "WHEN", "HOW", "MANY", "THE", "ARE", "ALL", "COPYBOOK", "TABLE",
        "PROGRAM", "CHANGE", "CICS", "SCREEN", "ENTRY", "POINT", "CODEBASE", "TOTAL", "NUMBER",
        "LINES", "ENTIRE", "THERE", "HAVE",
    ];
    rx.find_iter(&question.to_uppercase())
        .map(|m| m.as_str().to_string())
        .filter(|t| !skip.contains(&t.as_str()) && t.len() >= 3)
        .take(5)
        .collect()
}

pub fn query_neo4j(question: &str) -> Option<GraphContext> {
    let cfg = get_neo4j_config();
    let uri = cfg.get("uri")?.clone();
    let password = cfg.get("password")?.clone();
    if uri.is_empty() || password.is_empty() {
        return None;
    }
    let http = bolt_to_http(&uri)?;
    let user = cfg
        .get("user")
        .cloned()
        .unwrap_or_else(|| "neo4j".to_string());
    let tokens = tokenize(question);
    if tokens.is_empty() {
        return None;
    }

    let cypher = r#"
        MATCH (n)
        WHERE any(tok IN $tokens WHERE toUpper(n.name) CONTAINS tok)
        OPTIONAL MATCH (n)-[r]-(m)
        RETURN n.id AS nid, n.name AS name, n.kind AS kind,
               type(r) AS rel, m.id AS mid, m.name AS mname
        LIMIT 40
    "#;

    let body = json!({
        "statements": [{
            "statement": cypher,
            "parameters": { "tokens": tokens }
        }]
    });

    let auth = B64.encode(format!("{user}:{password}"));
    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(8))
        .build()
        .ok()?;
    let resp = client
        .post(format!("{http}/db/neo4j/tx/commit"))
        .header("Authorization", format!("Basic {auth}"))
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let data: Value = resp.json().ok()?;
    let rows = data["results"][0]["data"].as_array()?;
    let mut ctx = GraphContext {
        source: "neo4j_live".into(),
        ..Default::default()
    };
    let mut seen_e: HashSet<String> = HashSet::new();
    for row in rows {
        let row_data = row["row"].as_array()?;
        let nid = row_data.first().and_then(|v| v.as_str()).unwrap_or("");
        let name = row_data.get(1).and_then(|v| v.as_str());
        let kind = row_data.get(2).and_then(|v| v.as_str());
        let rel = row_data.get(3).and_then(|v| v.as_str());
        let mid = row_data.get(4).and_then(|v| v.as_str());
        let mname = row_data.get(5).and_then(|v| v.as_str());

        if !nid.is_empty() && seen_e.insert(nid.to_string()) {
            let mut ent = HashMap::new();
            ent.insert("id".into(), json!(nid));
            ent.insert("name".into(), json!(name));
            ent.insert("kind".into(), json!(kind));
            ctx.matched_entities.push(ent);
        }
        if let Some(rel_type) = rel {
            let mut edge = HashMap::new();
            edge.insert("from_id".into(), json!(nid));
            edge.insert("to_id".into(), json!(mid));
            edge.insert("from_name".into(), json!(name));
            edge.insert("to_name".into(), json!(mname));
            edge.insert("rel_type".into(), json!(rel_type));
            ctx.edges.push(edge);
        }
    }
    if ctx.matched_entities.is_empty() && ctx.edges.is_empty() {
        return None;
    }
    Some(ctx)
}
