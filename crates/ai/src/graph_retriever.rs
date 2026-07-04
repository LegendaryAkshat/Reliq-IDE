//! In-memory graph retriever over estate store.

use std::collections::{HashMap, HashSet};

use reliq_workspace::{
    EstateQueryEngine, EstateSnapshot, dependencies_of, dependents_of, entity_id,
};

use crate::config::MAX_GRAPH_HOPS;

#[derive(Debug, Clone, Default)]
pub struct GraphContext {
    pub matched_entities: Vec<HashMap<String, serde_json::Value>>,
    pub edges: Vec<HashMap<String, serde_json::Value>>,
    pub query_results: HashMap<String, serde_json::Value>,
    pub source: String,
}

impl GraphContext {
    pub fn to_text(&self) -> String {
        let mut lines = vec![format!("## Knowledge graph ({})", self.source)];
        if !self.query_results.is_empty() {
            lines.push("### Deterministic query results".into());
            for (k, v) in &self.query_results {
                lines.push(format!("- {k}: {v}"));
            }
        }
        if !self.matched_entities.is_empty() {
            lines.push("### Matched entities".into());
            for e in self.matched_entities.iter().take(15) {
                lines.push(format!(
                    "- [{}] {} (id={}) sources={}",
                    e.get("kind").and_then(|v| v.as_str()).unwrap_or(""),
                    e.get("name").and_then(|v| v.as_str()).unwrap_or(""),
                    e.get("id").and_then(|v| v.as_str()).unwrap_or(""),
                    e.get("source_files").cloned().unwrap_or_default(),
                ));
            }
        }
        if !self.edges.is_empty() {
            lines.push("### Related dependencies".into());
            for edge in self.edges.iter().take(25) {
                lines.push(format!(
                    "- ({}) -[{}]-> ({}) @ {}:{}",
                    edge.get("from_name").and_then(|v| v.as_str()).unwrap_or(""),
                    edge.get("rel_type").and_then(|v| v.as_str()).unwrap_or(""),
                    edge.get("to_name").and_then(|v| v.as_str()).unwrap_or(""),
                    edge.get("source_file")
                        .and_then(|v| v.as_str())
                        .unwrap_or(""),
                    edge.get("line").and_then(|v| v.as_u64()).unwrap_or(0),
                ));
            }
        }
        if lines.len() > 1 {
            lines.join("\n")
        } else {
            String::new()
        }
    }
}

pub struct GraphRetriever<'a> {
    store: &'a EstateSnapshot,
    qe: EstateQueryEngine<'a>,
}

impl<'a> GraphRetriever<'a> {
    pub fn new(store: &'a EstateSnapshot) -> Self {
        Self {
            store,
            qe: EstateQueryEngine::new(store),
        }
    }

    fn tokenize(question: &str) -> Vec<String> {
        let rx = regex::Regex::new(r"[A-Za-z][A-Za-z0-9_-]{2,}").unwrap();
        let skip = [
            "WHAT",
            "WHICH",
            "WHERE",
            "WHEN",
            "HOW",
            "MANY",
            "THE",
            "ARE",
            "ALL",
            "COPYBOOK",
            "TABLE",
            "PROGRAM",
            "PROGRAMS",
            "CHANGE",
            "DOES",
            "USE",
            "USED",
            "CICS",
            "SCREEN",
            "ENTRY",
            "POINT",
            "TOTAL",
            "NUMBER",
            "LINES",
            "ENTIRE",
            "CODEBASE",
            "SHOW",
            "LIST",
            "TELL",
            "ABOUT",
            "HAVE",
            "IMPLEMENT",
            "IMPLEMENTS",
            "CALCULATION",
            "CALCULATE",
            "DEFINED",
            "PROJECT",
            "THIS",
        ];
        let mut tokens: Vec<String> = rx
            .find_iter(&question.to_uppercase())
            .map(|m| m.as_str().to_string())
            .filter(|t| !skip.contains(&t.as_str()) && t.len() >= 3)
            .collect();
        for term in reliq_graph::expand_query_terms(question) {
            if term.len() >= 3 {
                let upper = term.to_uppercase();
                if !skip.contains(&upper.as_str())
                    && !tokens.iter().any(|t| t.eq_ignore_ascii_case(&term))
                {
                    tokens.push(upper);
                }
            }
        }
        tokens
    }

    fn match_entities(&self, tokens: &[String]) -> Vec<String> {
        let mut matched = Vec::new();
        for (eid, ent) in &self.store.entities {
            let name = ent.name.to_uppercase();
            let hay = format!("{} {:?}", ent.name, ent.properties).to_lowercase();
            if tokens.iter().any(|tok| {
                let upper = tok.to_uppercase();
                name.contains(&upper) || upper.contains(&name) || hay.contains(&tok.to_lowercase())
            }) {
                matched.push(eid.clone());
            }
            if matched.len() >= 20 {
                break;
            }
        }
        matched
    }

    fn edge_dict(
        &self,
        edge: &reliq_workspace::DependencyEdge,
    ) -> HashMap<String, serde_json::Value> {
        let src = self.store.entities.get(&edge.from_id);
        let tgt = self.store.entities.get(&edge.to_id);
        let mut m = HashMap::new();
        m.insert("from_id".into(), serde_json::json!(edge.from_id));
        m.insert("to_id".into(), serde_json::json!(edge.to_id));
        m.insert(
            "from_name".into(),
            serde_json::json!(src.map(|s| s.name.as_str()).unwrap_or(&edge.from_id)),
        );
        m.insert(
            "to_name".into(),
            serde_json::json!(tgt.map(|t| t.name.as_str()).unwrap_or(&edge.to_id)),
        );
        m.insert("rel_type".into(), serde_json::json!(edge.rel_type));
        m.insert("source_file".into(), serde_json::json!(edge.source_file));
        m.insert("line".into(), serde_json::json!(edge.line));
        m
    }

    fn expand_neighbors(
        &self,
        seed_ids: &[String],
        hops: usize,
    ) -> Vec<HashMap<String, serde_json::Value>> {
        let mut seen_edges: HashSet<(String, String, String)> = HashSet::new();
        let mut result = Vec::new();
        let mut frontier: HashSet<String> = seed_ids.iter().cloned().collect();
        let mut visited = frontier.clone();

        for _ in 0..hops {
            let mut nxt = HashSet::new();
            for eid in &frontier {
                for edge in dependencies_of(self.store, eid) {
                    let key = (
                        edge.from_id.clone(),
                        edge.to_id.clone(),
                        edge.rel_type.clone(),
                    );
                    if seen_edges.insert(key) {
                        result.push(self.edge_dict(edge));
                    }
                    nxt.insert(edge.to_id.clone());
                }
                for edge in dependents_of(self.store, eid) {
                    let key = (
                        edge.from_id.clone(),
                        edge.to_id.clone(),
                        edge.rel_type.clone(),
                    );
                    if seen_edges.insert(key) {
                        result.push(self.edge_dict(edge));
                    }
                    nxt.insert(edge.from_id.clone());
                }
            }
            nxt = nxt.difference(&visited).cloned().collect();
            visited.extend(nxt.iter().cloned());
            frontier = nxt;
            if frontier.is_empty() {
                break;
            }
        }
        result
    }

    fn run_deterministic_queries(&self, question: &str) -> HashMap<String, serde_json::Value> {
        let ql = question.to_lowercase();
        let mut results = HashMap::new();
        if ql.contains("how many") || ql.contains("count") || ql.contains("total number") {
            if ql.contains("line") {
                results.insert(
                    "total_lines".into(),
                    serde_json::json!(self.qe.total_lines()),
                );
            }
            if ql.contains("cics") && ql.contains("screen") {
                results.insert(
                    "cics_screens".into(),
                    serde_json::json!(self.qe.count_cics_screens()),
                );
            }
            if ql.contains("entry") {
                results.insert(
                    "entry_points".into(),
                    serde_json::json!(self.qe.entry_points().len()),
                );
            }
            if ql.contains("table") {
                results.insert(
                    "table_count".into(),
                    serde_json::json!(self.qe.count_entities("table")),
                );
            }
            if ql.contains("copybook") {
                results.insert(
                    "copybook_count".into(),
                    serde_json::json!(self.qe.count_entities("copybook")),
                );
            }
            if ql.contains("program") {
                results.insert(
                    "program_count".into(),
                    serde_json::json!(self.qe.count_entities("program")),
                );
            }
        }
        if ql.contains("entry point") {
            let eps: Vec<_> = self.qe.entry_points().into_iter().take(20).collect();
            results.insert("entry_points".into(), serde_json::json!(eps));
        }
        if ql.contains("impact") || ql.contains("change") || ql.contains("what if") {
            for tok in Self::tokenize(question) {
                for kind in ["copybook", "table", "program"] {
                    let report = self.qe.impact_of_entity(kind, &tok);
                    if report
                        .get("direct_dependents")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0)
                        > 0
                    {
                        results.insert(format!("impact_{kind}_{tok}"), serde_json::json!(report));
                        return results;
                    }
                }
            }
        }
        results
    }

    pub fn retrieve(&self, question: &str, seed_entity_id: Option<&str>) -> GraphContext {
        if let Some(mut neo) = crate::neo4j::query_neo4j(question)
            && (!neo.matched_entities.is_empty() || !neo.edges.is_empty())
        {
            neo.query_results = self.run_deterministic_queries(question);
            return neo;
        }

        let mut ctx = GraphContext {
            source: "estate_store".into(),
            ..Default::default()
        };
        ctx.query_results = self.run_deterministic_queries(question);

        let tokens = Self::tokenize(question);
        let mut seed_ids: Vec<String> = seed_entity_id
            .map(|s| vec![s.to_string()])
            .unwrap_or_default();
        if seed_ids.is_empty() {
            seed_ids = self.match_entities(&tokens);
        }

        ctx.matched_entities = seed_ids
            .iter()
            .filter_map(|eid| {
                self.store.entities.get(eid).map(|ent| {
                    let mut m = HashMap::new();
                    m.insert("id".into(), serde_json::json!(eid));
                    m.insert("kind".into(), serde_json::json!(ent.kind));
                    m.insert("name".into(), serde_json::json!(ent.name));
                    m.insert("source_files".into(), serde_json::json!(ent.source_files));
                    m
                })
            })
            .collect();
        ctx.edges = self.expand_neighbors(&seed_ids, MAX_GRAPH_HOPS);
        ctx
    }

    pub fn seed_from_focus(&self, focus: &HashMap<String, String>) -> Option<String> {
        let stem = focus.get("program_name").cloned().or_else(|| {
            focus.get("name").map(|n| {
                std::path::Path::new(n)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or(n.as_str())
                    .to_uppercase()
            })
        })?;
        for kind in ["program", "copybook", "jcl_job"] {
            let candidate = entity_id(kind, &stem);
            if self.store.entities.contains_key(&candidate) {
                return Some(candidate);
            }
        }
        None
    }
}
