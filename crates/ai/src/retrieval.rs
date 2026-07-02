//! Hybrid retrieval — business search, graph, regex, vector with RRF merge.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;
use reliq_graph::{business_score, expand_query_terms, search_business_logic};
use reliq_workspace::{entity_id, EstateSnapshot, IndexResult, WorkspaceResponse};
use serde::{Deserialize, Serialize};

use crate::browse_context::{enrich_question_for_focus, focus_search_terms};
use crate::config::{is_chat_configured, is_embeddings_configured, max_context_chunks, max_regex_matches};
use crate::graph_retriever::GraphRetriever;
use crate::project_overview::{
    build_project_overview, format_overview_answer, is_overview_query, program_purpose_hint,
    ProjectOverview,
};
use crate::regex_search::{regex_search_index, suggest_regex_from_question};
use crate::vector_store::load_vector_store;

const RRF_K: f32 = 60.0;

const REGEX_STOP_TERMS: &[&str] = &[
    "project", "codebase", "about", "tell", "this", "that", "what", "describe", "overview", "estate",
    "workspace", "application", "entire", "whole", "something", "does", "summarize", "summary",
];

fn is_regex_stop_term(term: &str) -> bool {
    REGEX_STOP_TERMS
        .iter()
        .any(|s| s.eq_ignore_ascii_case(term))
}

fn normalize_display_path(path: &str) -> String {
    path.strip_prefix(r"\\?\").unwrap_or(path).to_string()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RagMode {
    Graph,
    Hybrid,
    Llm,
}

impl RagMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Graph => "graph",
            Self::Hybrid => "hybrid",
            Self::Llm => "llm",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnswerEvidence {
    pub citation: String,
    pub snippet: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnswerBlock {
    pub program: String,
    pub score: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purpose: Option<String>,
    pub evidences: Vec<AnswerEvidence>,
}

#[derive(Debug, Clone)]
struct ProgramHitGroup {
    program: String,
    score: f32,
    evidences: Vec<AnswerEvidence>,
    source_types: HashSet<String>,
}

static WEAK_CONDITION_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^[A-Z0-9][A-Z0-9-]*\s*=\s*").unwrap()
});

static PROGRAM_TOKEN_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b[A-Z][A-Z0-9]{3,}\b").unwrap()
});

#[derive(Debug, Clone)]
pub struct RetrievalHit {
    pub id: String,
    pub label: String,
    pub kind: String,
    pub detail: String,
    pub citation: String,
    pub score: f32,
    pub source_type: String,
}

#[derive(Debug, Clone)]
pub struct RetrievalBundle {
    pub hits: Vec<RetrievalHit>,
    pub mode: RagMode,
    pub context_block: String,
    pub overview: Option<ProjectOverview>,
}

pub fn rag_modes_available() -> HashMap<String, bool> {
    HashMap::from([
        ("graph".into(), true),
        ("vector_lexical".into(), true),
        (
            "vector_semantic".into(),
            is_embeddings_configured(),
        ),
        ("llm_chat".into(), is_chat_configured()),
    ])
}

#[derive(Debug, Clone)]
pub struct DomainSearchResult {
    pub bundle: RetrievalBundle,
    pub answer_blocks: Vec<AnswerBlock>,
    pub answer_text: String,
}

pub fn domain_search(
    question: &str,
    focus: Option<&HashMap<String, String>>,
    store: &EstateSnapshot,
    root: &Path,
    index: &IndexResult,
    workspace: Option<&WorkspaceResponse>,
) -> DomainSearchResult {
    let bundle = retrieve_all(question, focus, store, root, index, workspace);
    let answer_blocks = if is_overview_query(question) || bundle.hits.is_empty() {
        vec![]
    } else {
        build_answer_blocks(store, &bundle.hits, question)
    };
    let answer_text = if is_overview_query(question) {
        format_overview_answer(&bundle, question)
    } else {
        format_domain_answer(store, &bundle, question)
    };
    DomainSearchResult {
        bundle,
        answer_blocks,
        answer_text,
    }
}

pub fn prefers_semantic_retrieval(query: &str) -> bool {
    if is_overview_query(query) {
        return false;
    }
    let words: Vec<&str> = query.split_whitespace().collect();
    if words.len() <= 3 {
        return false;
    }
    let program_tokens: Vec<_> = PROGRAM_TOKEN_RE.find_iter(query).collect();
    if program_tokens.len() == 1 && words.len() <= 5 {
        return false;
    }
    words.len() >= 6
}

pub fn retrieve_all(
    question: &str,
    focus: Option<&HashMap<String, String>>,
    store: &EstateSnapshot,
    root: &Path,
    index: &IndexResult,
    workspace: Option<&WorkspaceResponse>,
) -> RetrievalBundle {
    let enriched = enrich_question_for_focus(question, focus);
    if is_overview_query(&enriched) {
        return build_project_overview(store, root, workspace);
    }
    let mut ranked_lists: Vec<Vec<String>> = Vec::new();
    let mut hit_map: HashMap<String, RetrievalHit> = HashMap::new();
    let mut used_vector = false;
    let mut used_semantic = false;

    // Business logic search (always)
    let bl = search_business_logic(store, &enriched, 12, Some(root), Some(index));
    let mut bl_ids = Vec::new();
    if let Some(results) = bl.get("results").and_then(|v| v.as_array()) {
        for (rank, hit) in results.iter().enumerate() {
            let program = hit
                .get("program")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let name = if program.is_empty() {
                hit.get("business_rule")
                    .and_then(|v| v.as_str())
                    .or_else(|| hit.get("paragraph").and_then(|v| v.as_str()))
                    .unwrap_or("unknown")
            } else {
                program
            };
            let kind = hit
                .get("entity_kind")
                .and_then(|v| v.as_str())
                .unwrap_or("program");
            let score = hit.get("score").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
            let evidence = hit
                .get("evidence")
                .and_then(|v| v.as_array())
                .and_then(|a| a.first());
            let text = evidence
                .and_then(|e| e.get("text").and_then(|v| v.as_str()))
                .unwrap_or("");
            let location = evidence
                .and_then(|e| e.get("location").and_then(|v| v.as_str()))
                .unwrap_or("");
            let loc_key = location
                .replace('/', "_")
                .replace('\\', "_")
                .replace(':', "_");
            let id = format!("business:{name}:{kind}:{loc_key}");
            bl_ids.push(id.clone());
            hit_map.insert(
                id.clone(),
                RetrievalHit {
                    label: name.to_string(),
                    kind: kind.to_string(),
                    detail: if text.is_empty() {
                        location.to_string()
                    } else {
                        text.to_string()
                    },
                    citation: if location.is_empty() {
                        String::new()
                    } else {
                        location.to_string()
                    },
                    score,
                    source_type: "business_logic".into(),
                    id,
                },
            );
            let _ = rank;
        }
    }
    if !bl_ids.is_empty() {
        ranked_lists.push(bl_ids);
    }

    // Graph retriever
    let graph = GraphRetriever::new(store);
    let mut seed = focus.and_then(|f| graph.seed_from_focus(f));
    if seed.is_none() {
        if let Some(f) = focus {
            let stem = f
                .get("program_name")
                .cloned()
                .or_else(|| {
                    f.get("name").map(|n| {
                        Path::new(n)
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or(n.as_str())
                            .to_uppercase()
                    })
                })
                .unwrap_or_default();
            for kind in ["program", "copybook", "jcl_job"] {
                let candidate = entity_id(kind, &stem);
                if store.entities.contains_key(&candidate) {
                    seed = Some(candidate);
                    break;
                }
            }
        }
    }
    let graph_ctx = graph.retrieve(&enriched, seed.as_deref());
    let mut graph_ids = Vec::new();
    for ent in graph_ctx.matched_entities.iter().take(12) {
        let name = ent.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let kind = ent.get("kind").and_then(|v| v.as_str()).unwrap_or("entity");
        let eid = ent.get("id").and_then(|v| v.as_str()).unwrap_or(name);
        let sources = ent
            .get("source_files")
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str())
                    .take(1)
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_default();
        let id = format!("graph:{eid}");
        graph_ids.push(id.clone());
        hit_map.entry(id.clone()).or_insert(RetrievalHit {
            id: id.clone(),
            label: name.to_string(),
            kind: kind.to_string(),
            detail: sources.clone(),
            citation: sources,
            score: 0.5,
            source_type: "graph".into(),
        });
    }
    if !graph_ids.is_empty() {
        ranked_lists.push(graph_ids);
    }

    // Regex source search — identifiers plus expanded domain terms (e.g. interest)
    let mut regex_terms: Vec<String> = Vec::new();
    if let Some(tok) = suggest_regex_from_question(&enriched) {
        regex_terms.push(tok);
    }
    for term in expand_query_terms(&enriched) {
        if term.len() >= 4
            && !is_regex_stop_term(&term)
            && !regex_terms.iter().any(|t| t.eq_ignore_ascii_case(&term))
        {
            regex_terms.push(term);
        }
    }
    if let Some(f) = focus {
        if let Some(name) = f.get("name") {
            if let Some(stem) = name.split('.').next() {
                if stem.len() >= 3 {
                    regex_terms.push(stem.to_string());
                }
            }
        }
    }
    let mut regex_ids = Vec::new();
    for tok in regex_terms.iter().take(8) {
        let regex_result = regex_search_index(index, &regex::escape(tok), max_regex_matches());
        for m in regex_result.matches.iter().take(10) {
            let id = format!("regex:{}:{}", m.path, m.line);
            if hit_map.contains_key(&id) {
                continue;
            }
            regex_ids.push(id.clone());
            hit_map.insert(
                id.clone(),
                RetrievalHit {
                    id,
                    label: m.path.clone(),
                    kind: "source".into(),
                    detail: m.text.chars().take(120).collect(),
                    citation: format!("{}:{}", m.path, m.line),
                    score: 0.4,
                    source_type: "regex".into(),
                },
            );
            if regex_ids.len() >= 10 {
                break;
            }
        }
        if regex_ids.len() >= 10 {
            break;
        }
    }
    if !regex_ids.is_empty() {
        ranked_lists.push(regex_ids);
    }

    // Vector search (semantic or lexical fallback)
    let vector = load_vector_store(root, Some(index));
    if vector.has_chunks() {
        used_vector = true;
        let allow_semantic = prefers_semantic_retrieval(&enriched);
        used_semantic =
            allow_semantic && is_embeddings_configured() && vector.has_semantic_embeddings();
        let search_q = format!("{} {}", enriched, focus_search_terms(focus));
        if let Ok(vhits) = vector.search_with_options(search_q.trim(), max_context_chunks(), allow_semantic) {
            let source_type = if used_semantic {
                "vector"
            } else {
                "vector_lexical"
            };
            let mut v_ids = Vec::new();
            for h in vhits {
                let label = h
                    .chunk
                    .metadata
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or(&h.chunk.id)
                    .to_string();
                let kind = h
                    .chunk
                    .metadata
                    .get("kind")
                    .or_else(|| h.chunk.metadata.get("type"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("chunk");
                let citation = h
                    .chunk
                    .metadata
                    .get("path")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let id = format!("{source_type}:{}", h.chunk.id);
                v_ids.push(id.clone());
                hit_map.insert(
                    id.clone(),
                    RetrievalHit {
                        id,
                        label: label.clone(),
                        kind: kind.to_string(),
                        detail: h.chunk.text.chars().take(200).collect(),
                        citation,
                        score: h.score,
                        source_type: source_type.into(),
                    },
                );
            }
            if !v_ids.is_empty() {
                ranked_lists.push(v_ids);
            }
        }
    }

    let hits = rrf_merge(&ranked_lists, &mut hit_map, 12);
    let mode = if is_chat_configured() {
        RagMode::Llm
    } else if used_vector {
        RagMode::Hybrid
    } else {
        RagMode::Graph
    };

    let context_block = format_retrieval_context(&hits, &enriched);

    RetrievalBundle {
        hits,
        mode,
        context_block,
        overview: None,
    }
}

fn rrf_merge(
    ranked_lists: &[Vec<String>],
    hit_map: &mut HashMap<String, RetrievalHit>,
    cap: usize,
) -> Vec<RetrievalHit> {
    let mut scores: HashMap<String, f32> = HashMap::new();
    for list in ranked_lists {
        for (rank, id) in list.iter().enumerate() {
            *scores.entry(id.clone()).or_default() += 1.0 / (RRF_K + rank as f32 + 1.0);
        }
    }
    let mut ordered: Vec<(String, f32)> = scores.into_iter().collect();
    ordered.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    ordered
        .into_iter()
        .take(cap)
        .filter_map(|(id, rrf)| {
            hit_map.get_mut(&id).map(|h| {
                h.score = rrf;
                h.clone()
            })
        })
        .collect()
}

fn format_retrieval_context(hits: &[RetrievalHit], question: &str) -> String {
    let mut lines = vec![format!("## Retrieval for: {question}")];
    for h in hits {
        let cite = if h.citation.is_empty() {
            String::new()
        } else {
            format!(" @ {}", h.citation)
        };
        lines.push(format!(
            "- [{}] {} ({}, score {:.2}) — {}{}",
            h.source_type, h.label, h.kind, h.score, h.detail, cite
        ));
    }
    lines.join("\n")
}

pub fn format_retrieval_answer(
    store: &EstateSnapshot,
    bundle: &RetrievalBundle,
    question: &str,
) -> String {
    format_domain_answer(store, bundle, question)
}

fn program_from_path(path: &str) -> Option<String> {
    let normalized = normalize_display_path(path);
    let stem = Path::new(&normalized)
        .file_stem()
        .and_then(|s| s.to_str())?
        .to_uppercase();
    if stem.len() >= 4 && stem.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        Some(stem)
    } else {
        None
    }
}

fn program_from_hit(hit: &RetrievalHit) -> String {
    if hit.kind == "program" {
        return hit.label.to_uppercase();
    }
    if let Some((prog, _)) = hit.citation.split_once(':') {
        if prog.len() >= 4
            && prog
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
            && !prog.contains('\\')
            && !prog.contains('/')
        {
            return prog.to_uppercase();
        }
    }
    if let Some(p) = program_from_path(&hit.citation) {
        return p;
    }
    if let Some(p) = program_from_path(&hit.label) {
        return p;
    }
    let label = hit.label.trim();
    if label.len() >= 4
        && label.len() <= 12
        && label
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !label.contains('\\')
        && !label.contains('/')
    {
        return label.to_uppercase();
    }
    label.to_uppercase()
}

fn evidence_from_hit(hit: &RetrievalHit) -> AnswerEvidence {
    let citation = if hit.citation.is_empty() {
        normalize_display_path(&hit.label)
    } else {
        normalize_display_path(&hit.citation)
    };
    let snippet = if hit.detail.is_empty() {
        hit.kind.clone()
    } else {
        hit.detail.chars().take(120).collect()
    };
    AnswerEvidence { citation, snippet }
}

fn query_terms_match_text(terms: &[String], text: &str) -> f32 {
    let hay = text.to_lowercase();
    if terms.is_empty() {
        return 0.0;
    }
    let matched = terms
        .iter()
        .filter(|t| t.len() >= 3 && hay.contains(t.as_str()))
        .count();
    (matched as f32 / terms.len() as f32 * 0.35).min(0.35)
}

fn program_rerank_boost(
    store: &EstateSnapshot,
    program: &str,
    evidences: &[AnswerEvidence],
    query: &str,
    source_types: &HashSet<String>,
) -> f32 {
    let terms = expand_query_terms(query);
    let combined: String = evidences
        .iter()
        .map(|e| format!("{} {}", e.snippet, e.citation))
        .collect::<Vec<_>>()
        .join(" ");
    let mut boost = query_terms_match_text(&terms, &combined);

    let domain_score = business_score(
        query,
        program,
        None,
        &combined,
        &[],
        0.0,
        0.85,
        0.0,
        0.5,
        0.0,
    ) as f32;
    boost += (domain_score * 0.25).min(0.25);

    let prog_id = entity_id("program", program);
    if store.entities.contains_key(&prog_id) {
        boost += 0.15;
    }

    let extra_sources = source_types.len().saturating_sub(1).min(2);
    boost += extra_sources as f32 * 0.1;

    let query_domain: Vec<String> = terms.iter().filter(|t| t.len() >= 4).cloned().collect();
    let all_weak = !evidences.is_empty()
        && evidences.iter().all(|e| {
            WEAK_CONDITION_RE.is_match(e.snippet.trim())
                && !query_domain
                    .iter()
                    .any(|t| e.snippet.to_lowercase().contains(t.as_str()))
        });
    if all_weak {
        boost -= 0.15;
    }
    boost
}

pub fn collapse_hits_by_program(
    store: &EstateSnapshot,
    hits: &[RetrievalHit],
    query: &str,
) -> Vec<ProgramHitGroup> {
    let mut groups: HashMap<String, ProgramHitGroup> = HashMap::new();
    for hit in hits {
        let program = program_from_hit(hit);
        let entry = groups.entry(program.clone()).or_insert(ProgramHitGroup {
            program: program.clone(),
            score: hit.score,
            evidences: Vec::new(),
            source_types: HashSet::new(),
        });
        if hit.score > entry.score {
            entry.score = hit.score;
        }
        entry.source_types.insert(hit.source_type.clone());
        let ev = evidence_from_hit(hit);
        if entry.evidences.len() < 2
            && !entry
                .evidences
                .iter()
                .any(|e| e.citation == ev.citation && e.snippet == ev.snippet)
        {
            entry.evidences.push(ev);
        }
    }
    let mut ordered: Vec<ProgramHitGroup> = groups.into_values().collect();
    ordered.sort_by(|a, b| {
        let boost_a = program_rerank_boost(store, &a.program, &a.evidences, query, &a.source_types);
        let boost_b = program_rerank_boost(store, &b.program, &b.evidences, query, &b.source_types);
        (b.score + boost_b)
            .partial_cmp(&(a.score + boost_a))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    ordered.truncate(8);
    ordered
}

pub fn build_answer_blocks(
    store: &EstateSnapshot,
    hits: &[RetrievalHit],
    query: &str,
) -> Vec<AnswerBlock> {
    collapse_hits_by_program(store, hits, query)
        .into_iter()
        .map(|g| AnswerBlock {
            program: g.program.clone(),
            score: g.score,
            purpose: Some(program_purpose_hint(&g.program)),
            evidences: g.evidences,
        })
        .collect()
}

pub fn format_domain_answer(
    store: &EstateSnapshot,
    bundle: &RetrievalBundle,
    question: &str,
) -> String {
    if bundle.hits.is_empty() {
        return String::new();
    }
    let topic = question.trim().trim_end_matches('?');
    let mode_label = match bundle.mode {
        RagMode::Hybrid => "hybrid graph + vector search",
        RagMode::Graph => "graph search",
        RagMode::Llm => "retrieval context",
    };
    let groups = collapse_hits_by_program(store, &bundle.hits, question);
    if groups.is_empty() {
        return String::new();
    }
    let mut lines = vec![format!(
        "Programs related to \"{topic}\" ({mode_label}):"
    )];
    for (i, g) in groups.iter().enumerate() {
        let purpose = program_purpose_hint(&g.program);
        lines.push(format!(
            "\n{}. {} — {} (score {:.2})",
            i + 1,
            g.program,
            purpose,
            g.score
        ));
        for ev in &g.evidences {
            let cite = normalize_display_path(&ev.citation);
            if ev.snippet.is_empty() {
                lines.push(format!("   • {cite}"));
            } else {
                lines.push(format!("   • {} ({cite})", ev.snippet.chars().take(100).collect::<String>()));
            }
        }
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rrf_dedupes_same_id() {
        let mut map = HashMap::new();
        map.insert(
            "a".into(),
            RetrievalHit {
                id: "a".into(),
                label: "A".into(),
                kind: "program".into(),
                detail: "d".into(),
                citation: String::new(),
                score: 0.0,
                source_type: "graph".into(),
            },
        );
        let lists = vec![vec!["a".into()], vec!["a".into()]];
        let merged = rrf_merge(&lists, &mut map, 5);
        assert_eq!(merged.len(), 1);
        assert!(merged[0].score > 0.01);
    }

    #[test]
    fn collapse_merges_same_program_hits() {
        let hits = vec![
            RetrievalHit {
                id: "b1".into(),
                label: "CBACT04C".into(),
                kind: "paragraph".into(),
                detail: "para 462".into(),
                citation: "CBACT04C:462".into(),
                score: 0.65,
                source_type: "business_logic".into(),
            },
            RetrievalHit {
                id: "b2".into(),
                label: "CBACT04C".into(),
                kind: "business_rule".into(),
                detail: "DISCGRP-STATUS = '23'".into(),
                citation: "app/cbl/CBACT04C.cbl".into(),
                score: 0.42,
                source_type: "business_logic".into(),
            },
            RetrievalHit {
                id: "b3".into(),
                label: "CBACT04C".into(),
                kind: "paragraph".into(),
                detail: "para 415".into(),
                citation: "CBACT04C:415".into(),
                score: 0.45,
                source_type: "business_logic".into(),
            },
            RetrievalHit {
                id: "b4".into(),
                label: "CBACT04C".into(),
                kind: "business_rule".into(),
                detail: "more".into(),
                citation: "app/cbl/CBACT04C.cbl".into(),
                score: 0.35,
                source_type: "business_logic".into(),
            },
            RetrievalHit {
                id: "b5".into(),
                label: "CBACT04C".into(),
                kind: "paragraph".into(),
                detail: "para 400".into(),
                citation: "CBACT04C:400".into(),
                score: 0.3,
                source_type: "business_logic".into(),
            },
        ];
        let groups = collapse_hits_by_program(&EstateSnapshot::empty(Path::new(".")), &hits, "interest");
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].program, "CBACT04C");
        assert!(groups[0].evidences.len() <= 2);
    }

    #[test]
    fn program_rerank_prefers_domain_program() {
        let store = EstateSnapshot::empty(Path::new("."));
        let hits = vec![
            RetrievalHit {
                id: "a".into(),
                label: "CBACT04C".into(),
                kind: "business_rule".into(),
                detail: "DISCGRP-STATUS = '23'".into(),
                citation: "app/cbl/CBACT04C.cbl".into(),
                score: 0.9,
                source_type: "business_logic".into(),
            },
            RetrievalHit {
                id: "b".into(),
                label: "CBINT01C".into(),
                kind: "program".into(),
                detail: "COMPUTE WS-INTEREST = WS-BALANCE * WS-RATE".into(),
                citation: "app/cbl/CBINT01C.cbl:42".into(),
                score: 0.7,
                source_type: "regex".into(),
            },
        ];
        let groups = collapse_hits_by_program(&store, &hits, "interest calculation");
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].program, "CBINT01C");
    }

    #[test]
    fn prefers_semantic_retrieval_classifies_short_lookup() {
        assert!(!prefers_semantic_retrieval("CBINT01C"));
        assert!(!prefers_semantic_retrieval("interest calculation"));
        assert!(prefers_semantic_retrieval(
            "Which programs implement interest calculation for mortgage accounts"
        ));
    }
}
