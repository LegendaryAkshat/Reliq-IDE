use std::collections::HashMap;
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;
use reliq_workspace::{
    EstateQueryEngine, EstateSnapshot, IndexResult, WorkspaceResponse, entities_by_kind,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::answer_sanitize::sanitize_llm_answer;
use crate::browse_context::{build_focus_context, enrich_question_for_focus};
use crate::claim_verifier::{UnverifiableClaim, verify_answer};
use crate::config::is_chat_configured;
use crate::estate_evidence::build_evidence_summary;
use crate::project_overview::{format_overview_answer, is_overview_query};
use crate::providers;
use crate::retrieval::{AnswerBlock, RetrievalHit, domain_search, retrieve_all};

const SYSTEM_PROMPT: &str = "You are a mainframe codebase expert assistant for COBOL, JCL, DB2, CICS estates.\n\
Answer using ONLY the provided EVIDENCE BUNDLE and context.\n\
Every factual claim MUST cite a program name, copybook, table, job, dataset, file path, and line number from evidence.\n\
Never invent CALLS, READS, WRITES, EXECUTES, or other relationships that are not in the evidence.\n\
If evidence is insufficient, reply exactly: No evidence found in the estate graph.\n\
Be concise and structured. Never ask the user to provide source files.";

const NO_EVIDENCE_ANSWER: &str =
    "No evidence found in the estate graph.\n\nBuild or refresh the estate index, then ask with a specific program, copybook, table, or job name.";

fn evidence_or_silence(question: &str, rag: &RagContext) -> Option<ChatResponse> {
    if GREETING_RE.is_match(question) || is_overview_query(question) {
        return None;
    }
    if rag.evidence_count > 0 || !rag.answer_blocks.is_empty() || !rag.hits.is_empty() {
        return None;
    }
    Some(ChatResponse {
        answer: NO_EVIDENCE_ANSWER.to_string(),
        sources: rag.sources.clone(),
        context_preview: Some(rag.context.chars().take(3000).collect()),
        rag_mode: Some("evidence-or-silence".into()),
        answer_blocks: Some(Vec::new()),
        unverifiable_claims: Vec::new(),
        verified_citations: Vec::new(),
        evidence_count: Some(0),
    })
}

static IMPACT_QUERY_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b(impact|dependenc(?:y|ies)|depends?|blast\s+radius|affected\s+artifacts?)\b",
    )
    .unwrap()
});

static IMPACT_HISTORY_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)Impact analysis for\s+([A-Z0-9][A-Z0-9_-]*)").unwrap());

static IMPACT_DEICTIC_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b(it|this|that|the\s+program)\b").unwrap());

static GREETING_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^\s*(hello|hi|hey|howdy)\b").unwrap());

fn is_impact_query(message: &str) -> bool {
    IMPACT_QUERY_RE.is_match(message)
}

fn focus_program_target(focus: Option<&HashMap<String, String>>) -> Option<(String, String)> {
    let focus = focus?;
    let name = focus
        .get("program_name")
        .or_else(|| focus.get("name"))
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())?;
    let stem = name
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(name)
        .rsplit('.')
        .next()
        .unwrap_or(name)
        .to_uppercase();
    if stem.len() < 2 {
        return None;
    }
    let kind = focus
        .get("kind")
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "program".to_string());
    Some((kind, stem))
}

fn history_impact_target(history: &[(String, String)]) -> Option<(String, String)> {
    for (role, content) in history.iter().rev() {
        if role != "assistant" {
            continue;
        }
        if let Some(cap) = IMPACT_HISTORY_RE.captures(content) {
            let name = cap.get(1)?.as_str().to_uppercase();
            return Some(("program".to_string(), name));
        }
    }
    None
}

fn resolve_impact_target(
    message: &str,
    focus: Option<&HashMap<String, String>>,
    history: &[(String, String)],
    store: &EstateSnapshot,
) -> Option<(String, String)> {
    for word in message.split_whitespace() {
        let upper = word
            .trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_')
            .to_uppercase();
        if upper.len() >= 4
            && let Some(ent) = store.entities.values().find(|e| e.name == upper)
        {
            return Some((ent.kind.clone(), ent.name.clone()));
        }
    }

    if let Some(t) = focus_program_target(focus)
        && store
            .entities
            .values()
            .any(|e| e.name == t.1 && (e.kind == t.0 || t.0 == "program"))
    {
        if let Some(ent) = store.entities.values().find(|e| e.name == t.1) {
            return Some((ent.kind.clone(), ent.name.clone()));
        }
        return Some(t);
    }

    if let Some(t) = history_impact_target(history) {
        if store.entities.values().any(|e| e.name == t.1) {
            if let Some(ent) = store.entities.values().find(|e| e.name == t.1) {
                return Some((ent.kind.clone(), ent.name.clone()));
            }
        }
        return Some(t);
    }

    if IMPACT_DEICTIC_RE.is_match(message) {
        if let Some(t) = focus_program_target(focus) {
            return Some(t);
        }
        return history_impact_target(history);
    }

    focus_program_target(focus).or_else(|| history_impact_target(history))
}

fn format_impact_chat_answer(store: &EstateSnapshot, kind: &str, name: &str) -> ChatResponse {
    const RADIUS: usize = 3;
    let raw = reliq_graph::analyze_impact(store, kind, name, RADIUS);
    let summary = raw
        .get("impact_summary")
        .cloned()
        .unwrap_or(json!({}));
    let total = summary
        .get("total")
        .or_else(|| summary.get("total_affected"))
        .and_then(|v| v.as_u64())
        .unwrap_or(0) as usize;
    let affected = raw
        .get("affected_artifacts")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let coverage_note = raw
        .get("coverage_note")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let edges_scanned = raw
        .get("edges_scanned")
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    let estate_n = store.entities.len().max(1);
    let share_pct = (total as f64 * 100.0 / estate_n as f64).round() as u64;

    let mut lines = vec![format!(
        "Impact analysis for {name}: {total} affected artifact(s)."
    )];
    if !coverage_note.is_empty() {
        lines.push(coverage_note.to_string());
    } else if edges_scanned > 0 {
        lines.push(format!(
            "Scanned {edges_scanned} edges within radius {RADIUS}."
        ));
    }
    lines.push(format!(
        "Overall estate share: {total} of {estate_n} indexed entities (~{share_pct}%) are in the blast radius at radius {RADIUS}."
    ));
    if !affected.is_empty() {
        lines.push("Top dependents:".to_string());
        for item in affected.iter().take(8) {
            let aname = item
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown");
            let akind = item
                .get("type")
                .or_else(|| item.get("kind"))
                .and_then(|v| v.as_str())
                .unwrap_or("artifact");
            let depth = item
                .get("depth")
                .or_else(|| item.get("hop_distance"))
                .map(|v| format!(" (hop {v})"))
                .unwrap_or_default();
            lines.push(format!("- {aname} [{akind}]{depth}"));
        }
    } else {
        lines.push("No dependents found in the estate graph for this radius.".to_string());
    }

    ChatResponse {
        answer: lines.join("\n"),
        sources: vec![ChatSource {
            kind: "impact".into(),
            label: name.to_string(),
            detail: format!("{kind}:{name} radius={RADIUS} affected={total}"),
            score: None,
        }],
        context_preview: Some(lines.join("\n").chars().take(3000).collect()),
        rag_mode: Some("impact".into()),
        answer_blocks: Some(Vec::new()),
        unverifiable_claims: Vec::new(),
        verified_citations: Vec::new(),
        evidence_count: Some(affected.len().max(if total > 0 { 1 } else { 0 })),
    }
}

fn try_impact_answer(
    message: &str,
    history: &[(String, String)],
    focus: Option<&HashMap<String, String>>,
    store: Option<&EstateSnapshot>,
) -> Option<ChatResponse> {
    if !is_impact_query(message) {
        return None;
    }
    let store = store?;
    let (kind, name) = resolve_impact_target(message, focus, history, store)?;
    Some(format_impact_chat_answer(store, &kind, &name))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatSource {
    pub kind: String,
    pub label: String,
    pub detail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatResponse {
    pub answer: String,
    pub sources: Vec<ChatSource>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_preview: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rag_mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answer_blocks: Option<Vec<AnswerBlock>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unverifiable_claims: Vec<UnverifiableClaim>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub verified_citations: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evidence_count: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatStreamResult {
    pub tokens: Vec<String>,
    pub answer: String,
    pub sources: Vec<ChatSource>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_preview: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rag_mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answer_blocks: Option<Vec<AnswerBlock>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unverifiable_claims: Vec<UnverifiableClaim>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub verified_citations: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evidence_count: Option<usize>,
}

struct RagContext {
    context: String,
    sources: Vec<ChatSource>,
    enriched_question: String,
    rag_mode: String,
    answer_blocks: Vec<AnswerBlock>,
    hits: Vec<RetrievalHit>,
    evidence_count: usize,
}

fn blocks_to_sources(blocks: &[AnswerBlock]) -> Vec<ChatSource> {
    blocks
        .iter()
        .map(|b| ChatSource {
            kind: "program".into(),
            label: b.program.clone(),
            detail: b
                .evidences
                .first()
                .map(|e| e.citation.clone())
                .unwrap_or_default(),
            score: Some(b.score),
        })
        .collect()
}

fn hits_to_sources(hits: &[RetrievalHit]) -> Vec<ChatSource> {
    hits.iter()
        .map(|h| ChatSource {
            kind: h.source_type.clone(),
            label: h.label.clone(),
            detail: h.detail.chars().take(200).collect(),
            score: Some(h.score),
        })
        .collect()
}

fn keyword_boost_lines(message: &str, store: &EstateSnapshot) -> (Vec<String>, Vec<ChatSource>) {
    let lower = message.to_lowercase();
    let qe = EstateQueryEngine::new(store);
    let inv = qe.inventory_summary();
    let mut lines = Vec::new();
    let mut sources = Vec::new();

    if lower.contains("table") || lower.contains("db2") {
        let tables: Vec<String> = entities_by_kind(store, "table")
            .iter()
            .map(|e| e.name.clone())
            .collect();
        if !tables.is_empty() {
            lines.push(format!("Tables: {}", tables.join(", ")));
            sources.push(ChatSource {
                kind: "graph".into(),
                label: "DB2 Tables".into(),
                detail: tables.join(", "),
                score: None,
            });
        }
    }
    if lower.contains("copybook") {
        let cpy: Vec<String> = entities_by_kind(store, "copybook")
            .iter()
            .map(|e| e.name.clone())
            .take(20)
            .collect();
        if !cpy.is_empty() {
            lines.push(format!("Copybooks: {}", cpy.join(", ")));
            sources.push(ChatSource {
                kind: "graph".into(),
                label: "Copybooks".into(),
                detail: cpy.join(", "),
                score: None,
            });
        }
    }
    if (lower.contains("entry") || lower.contains("start"))
        && let Some(count) = inv.get("entry_points")
    {
        lines.push(format!("Entry points: {count}"));
    }
    if IMPACT_QUERY_RE.is_match(&lower) {
        for word in message.split_whitespace() {
            let upper = word
                .trim_matches(|c: char| !c.is_ascii_alphanumeric())
                .to_uppercase();
            if upper.len() >= 4
                && let Some(ent) = store.entities.values().find(|e| e.name == upper)
            {
                let impact = qe.impact_of_entity(&ent.kind, &ent.name);
                if let Some(summary) = impact.get("summary") {
                    lines.push(summary.to_string());
                    sources.push(ChatSource {
                        kind: "graph".into(),
                        label: ent.name.clone(),
                        detail: format!("{} ({})", ent.kind, ent.id),
                        score: None,
                    });
                    break;
                }
            }
        }
    }
    (lines, sources)
}

pub fn chat(
    message: &str,
    history: &[(String, String)],
    focus: Option<&HashMap<String, String>>,
    workspace: Option<&WorkspaceResponse>,
    store: Option<&EstateSnapshot>,
    root: Option<&Path>,
    index: Option<&IndexResult>,
) -> ChatResponse {
    if let Some(impact) = try_impact_answer(message, history, focus, store) {
        return impact;
    }
    if is_chat_configured()
        && let (Some(st), Some(root), Some(index)) = (store, root, index)
        && let Ok(resp) = rag_ask(message, history, focus, st, root, index, workspace)
    {
        return resp;
    }
    deterministic_chat(message, history, focus, workspace, store, root, index)
}

pub fn chat_stream(
    message: &str,
    history: &[(String, String)],
    focus: Option<&HashMap<String, String>>,
    workspace: Option<&WorkspaceResponse>,
    store: Option<&EstateSnapshot>,
    root: Option<&Path>,
    index: Option<&IndexResult>,
) -> ChatStreamResult {
    if let Some(impact) = try_impact_answer(message, history, focus, store) {
        return stream_from_response(impact);
    }
    if is_chat_configured()
        && let (Some(st), Some(root), Some(index)) = (store, root, index)
        && let Ok(rag) = build_rag_context(message, focus, st, root, index, workspace)
    {
        if let Some(silent) = evidence_or_silence(message, &rag) {
            return stream_from_response(silent);
        }
        let messages = rag_messages(history, &rag);
        if let Ok((tokens, answer)) = providers::stream_chat(&messages) {
            let answer = sanitize_llm_answer(&answer);
            let verified = verify_answer(&answer, st, &rag.answer_blocks, &rag.hits);
            return ChatStreamResult {
                tokens,
                answer: verified.answer,
                sources: rag.sources,
                context_preview: Some(rag.context.chars().take(3000).collect()),
                rag_mode: Some(rag.rag_mode),
                answer_blocks: Some(rag.answer_blocks),
                unverifiable_claims: verified.unverifiable_claims,
                verified_citations: verified.verified_citations,
                evidence_count: Some(rag.evidence_count),
            };
        }
    }
    let resp = deterministic_chat(message, history, focus, workspace, store, root, index);
    stream_from_response(resp)
}

/// Stream chat tokens, invoking `emit_token` for each token as it arrives from
/// the LLM provider. Falls back to deterministic chat with word-by-word emit.
pub fn chat_stream_with_callback<F>(
    message: &str,
    history: &[(String, String)],
    focus: Option<&HashMap<String, String>>,
    workspace: Option<&WorkspaceResponse>,
    store: Option<&EstateSnapshot>,
    root: Option<&Path>,
    index: Option<&IndexResult>,
    emit_token: &mut F,
) -> ChatStreamResult
where
    F: FnMut(usize, &str),
{
    if let Some(impact) = try_impact_answer(message, history, focus, store) {
        let answer = impact.answer.clone();
        emit_token(0, &answer);
        return stream_from_response(impact);
    }
    if is_chat_configured()
        && let (Some(st), Some(root), Some(index)) = (store, root, index)
        && let Ok(rag) = build_rag_context(message, focus, st, root, index, workspace)
    {
        if let Some(silent) = evidence_or_silence(message, &rag) {
            let answer = silent.answer.clone();
            emit_token(0, &answer);
            return stream_from_response(silent);
        }
        let messages = rag_messages(history, &rag);
        if let Ok((tokens, answer, _)) =
            providers::stream_chat_with_callback(&messages, emit_token)
        {
            let answer = sanitize_llm_answer(&answer);
            let verified = verify_answer(&answer, st, &rag.answer_blocks, &rag.hits);
            return ChatStreamResult {
                tokens,
                answer: verified.answer,
                sources: rag.sources,
                context_preview: Some(rag.context.chars().take(3000).collect()),
                rag_mode: Some(rag.rag_mode),
                answer_blocks: Some(rag.answer_blocks),
                unverifiable_claims: verified.unverifiable_claims,
                verified_citations: verified.verified_citations,
                evidence_count: Some(rag.evidence_count),
            };
        }
    }
    let resp = deterministic_chat(message, history, focus, workspace, store, root, index);
    let mut tokens = Vec::new();
    for (i, word) in resp.answer.split_whitespace().enumerate() {
        let chunk = if i == 0 {
            word.to_string()
        } else {
            format!(" {word}")
        };
        emit_token(i, &chunk);
        tokens.push(chunk);
    }
    ChatStreamResult {
        tokens,
        answer: resp.answer,
        sources: resp.sources,
        context_preview: resp.context_preview,
        rag_mode: resp.rag_mode,
        answer_blocks: resp.answer_blocks,
        unverifiable_claims: resp.unverifiable_claims,
        verified_citations: resp.verified_citations,
        evidence_count: resp.evidence_count,
    }
}

fn stream_from_response(resp: ChatResponse) -> ChatStreamResult {
    let tokens: Vec<String> = resp
        .answer
        .split_whitespace()
        .enumerate()
        .map(|(i, w)| {
            if i == 0 {
                w.to_string()
            } else {
                format!(" {w}")
            }
        })
        .collect();
    ChatStreamResult {
        tokens,
        answer: resp.answer,
        sources: resp.sources,
        context_preview: resp.context_preview,
        rag_mode: resp.rag_mode,
        answer_blocks: resp.answer_blocks,
        unverifiable_claims: resp.unverifiable_claims,
        verified_citations: resp.verified_citations,
        evidence_count: resp.evidence_count,
    }
}

fn build_rag_context(
    question: &str,
    focus: Option<&HashMap<String, String>>,
    store: &EstateSnapshot,
    root: &Path,
    index: &IndexResult,
    workspace: Option<&WorkspaceResponse>,
) -> Result<RagContext, String> {
    let enriched = enrich_question_for_focus(question, focus);
    let mut sources = Vec::new();
    let mut parts = Vec::new();

    if let Some(f) = focus {
        let focus_block = build_focus_context(store, root, index, f);
        if !focus_block.trim().is_empty() {
            parts.push(focus_block.clone());
            sources.push(ChatSource {
                kind: "browse".into(),
                label: f.get("name").cloned().unwrap_or_else(|| "open file".into()),
                detail: focus_block.chars().take(300).collect(),
                score: None,
            });
        }
    }

    let bundle = retrieve_all(&enriched, focus, store, root, index, workspace);
    let answer_blocks = crate::retrieval::build_answer_blocks(store, &bundle.hits, &enriched);
    let evidence = build_evidence_summary(&bundle.hits, &answer_blocks);
    parts.push(evidence.context_prefix.clone());
    if !bundle.context_block.is_empty() {
        parts.push(bundle.context_block.clone());
    }
    sources.extend(hits_to_sources(&bundle.hits));
    if sources.is_empty() {
        sources.extend(blocks_to_sources(&answer_blocks));
    }

    let context = if parts.is_empty() {
        "No indexed context available. Build the knowledge base and RAG index first.".to_string()
    } else {
        parts.join("\n\n")
    };

    Ok(RagContext {
        context,
        sources,
        enriched_question: enriched,
        rag_mode: if is_chat_configured() {
            "llm+evidence".into()
        } else {
            bundle.mode.as_str().into()
        },
        answer_blocks,
        hits: bundle.hits,
        evidence_count: evidence.evidence_count,
    })
}

fn rag_messages(history: &[(String, String)], rag: &RagContext) -> Vec<Value> {
    let mut messages = vec![json!({"role": "system", "content": SYSTEM_PROMPT})];
    for (role, content) in history.iter().rev().take(6).rev() {
        messages.push(json!({"role": role, "content": content}));
    }
    messages.push(json!({
        "role": "user",
        "content": format!(
            "Context:\n{}\n\nQuestion: {}",
            &rag.context.chars().take(14000).collect::<String>(),
            rag.enriched_question
        ),
    }));
    messages
}

fn rag_ask(
    question: &str,
    history: &[(String, String)],
    focus: Option<&HashMap<String, String>>,
    store: &EstateSnapshot,
    root: &Path,
    index: &IndexResult,
    workspace: Option<&WorkspaceResponse>,
) -> Result<ChatResponse, String> {
    let rag = build_rag_context(question, focus, store, root, index, workspace)?;
    if let Some(silent) = evidence_or_silence(question, &rag) {
        return Ok(silent);
    }
    let messages = rag_messages(history, &rag);
    let answer = providers::complete_chat(&messages)?;
    let answer = sanitize_llm_answer(&answer);
    let verified = verify_answer(&answer, store, &rag.answer_blocks, &rag.hits);
    Ok(ChatResponse {
        answer: verified.answer,
        sources: rag.sources,
        context_preview: Some(rag.context.chars().take(3000).collect()),
        rag_mode: Some(rag.rag_mode),
        answer_blocks: Some(rag.answer_blocks),
        unverifiable_claims: verified.unverifiable_claims,
        verified_citations: verified.verified_citations,
        evidence_count: Some(rag.evidence_count),
    })
}

fn deterministic_chat(
    message: &str,
    history: &[(String, String)],
    focus: Option<&HashMap<String, String>>,
    workspace: Option<&WorkspaceResponse>,
    store: Option<&EstateSnapshot>,
    root: Option<&Path>,
    index: Option<&IndexResult>,
) -> ChatResponse {
    if let Some(impact) = try_impact_answer(message, history, focus, store) {
        return impact;
    }
    let mut sources = Vec::new();
    let mut extra_lines = Vec::new();
    let mut rag_mode = Some("graph".to_string());

    if let (Some(st), Some(root), Some(index)) = (store, root, index) {
        let domain = domain_search(message, focus, st, root, index, workspace);
        let bundle = domain.bundle;
        let evidence = build_evidence_summary(&bundle.hits, &domain.answer_blocks);
        rag_mode = Some(format!("{}+evidence", bundle.mode.as_str()));
        let answer_blocks = if is_overview_query(message) || bundle.hits.is_empty() {
            None
        } else {
            Some(domain.answer_blocks.clone())
        };
        let mut answer_body = if is_overview_query(message) {
            format_overview_answer(&bundle, message)
        } else {
            domain.answer_text.clone()
        };
        if let Some(ref blocks) = answer_blocks {
            sources.extend(blocks_to_sources(blocks));
        } else {
            sources.extend(hits_to_sources(&bundle.hits));
        }

        if !is_overview_query(message) {
            let (boost_lines, boost_sources) = keyword_boost_lines(message, st);
            if !boost_lines.is_empty() {
                if answer_body.is_empty() {
                    answer_body = boost_lines.join("\n");
                } else {
                    answer_body.push_str("\n\nAdditional context:\n");
                    answer_body.push_str(&boost_lines.join("\n"));
                }
                sources.extend(boost_sources);
            }
        }

        let answer = if !answer_body.is_empty() {
            if is_overview_query(message) {
                answer_body
            } else {
                format!("Based on the estate knowledge graph:\n{answer_body}")
            }
        } else if GREETING_RE.is_match(message) {
            "Hello! I'm the RELIQ analysis assistant. Ask about programs, copybooks, tables, dependencies, or business logic in your workspace.".to_string()
        } else {
            NO_EVIDENCE_ANSWER.to_string()
        };

        let blocks_ref = answer_blocks.as_deref().unwrap_or(&[]);
        let verified = verify_answer(&answer, st, blocks_ref, &bundle.hits);

        if sources.is_empty() {
            sources.push(ChatSource {
                kind: "estate".into(),
                label: "Knowledge Graph".into(),
                detail: json!(st.stats).to_string(),
                score: None,
            });
        }

        return ChatResponse {
            context_preview: Some(bundle.context_block.chars().take(2000).collect()),
            answer: verified.answer,
            sources,
            rag_mode,
            answer_blocks,
            unverifiable_claims: verified.unverifiable_claims,
            verified_citations: verified.verified_citations,
            evidence_count: Some(evidence.evidence_count),
        };
    }

    if let Some(f) = focus
        && let Some(path) = f.get("path")
    {
        extra_lines.push(format!("Currently open file: {path}"));
    }

    let answer = if GREETING_RE.is_match(message) {
        "Hello! I'm the RELIQ analysis assistant running on the native Rust backend.".to_string()
    } else if extra_lines.is_empty() {
        "Build the knowledge base for this project to enable graph RAG answers.".to_string()
    } else {
        format!(
            "Based on the estate knowledge graph:\n{}",
            extra_lines.join("\n")
        )
    };

    ChatResponse {
        context_preview: Some(extra_lines.join("\n")),
        answer,
        sources,
        rag_mode,
        answer_blocks: None,
        unverifiable_claims: Vec::new(),
        verified_citations: Vec::new(),
        evidence_count: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use reliq_workspace::{DependencyEdge, EstateEntity, entity_id};
    use std::path::PathBuf;

    fn sample_store() -> EstateSnapshot {
        let root = PathBuf::from("/tmp/carddemo");
        let mut snap = EstateSnapshot::empty(&root);
        let prog = entity_id("program", "CBACT01C");
        let job = entity_id("jcl_job", "READACCT");
        let step = entity_id("jcl_step", "STEP05");
        snap.entities.insert(
            prog.clone(),
            EstateEntity {
                id: prog.clone(),
                kind: "program".into(),
                name: "CBACT01C".into(),
                properties: HashMap::new(),
                source_files: vec!["app/cbl/CBACT01C.cbl".into()],
                line_count: 100,
            },
        );
        snap.entities.insert(
            job.clone(),
            EstateEntity {
                id: job.clone(),
                kind: "jcl_job".into(),
                name: "READACCT".into(),
                properties: HashMap::new(),
                source_files: vec!["app/jcl/READACCT.jcl".into()],
                line_count: 40,
            },
        );
        snap.entities.insert(
            step.clone(),
            EstateEntity {
                id: step.clone(),
                kind: "jcl_step".into(),
                name: "STEP05".into(),
                properties: HashMap::new(),
                source_files: vec!["app/jcl/READACCT.jcl".into()],
                line_count: 10,
            },
        );
        // Dependents point TO the program (from_id = dependent, to_id = target).
        snap.edges.push(DependencyEdge {
            from_id: step.clone(),
            to_id: prog.clone(),
            rel_type: "EXECUTES".into(),
            source_file: "app/jcl/READACCT.jcl".into(),
            line: Some(12),
            properties: HashMap::new(),
            user_asserted: false,
        });
        snap.edges.push(DependencyEdge {
            from_id: job,
            to_id: prog,
            rel_type: "EXECUTES".into(),
            source_file: "app/jcl/READACCT.jcl".into(),
            line: Some(1),
            properties: HashMap::new(),
            user_asserted: false,
        });
        snap.rebuild_adjacency();
        snap
    }

    #[test]
    fn chat_uses_graph_fallback_when_unconfigured() {
        if is_chat_configured() {
            return;
        }
        let resp = chat("hello", &[], None, None, None, None, None);
        assert!(!resp.answer.is_empty());
        assert!(
            !resp.answer.contains("OPENAI_API_KEY") && !resp.answer.contains("OPENAI_KEY"),
            "unexpected env error in fallback: {}",
            resp.answer
        );
    }

    #[test]
    fn interest_query_does_not_match_impact_regex() {
        assert!(!IMPACT_QUERY_RE.is_match("Which programs implement interest calculation?"));
    }

    #[test]
    fn impact_followup_uses_focus_not_program_cards() {
        let store = sample_store();
        let mut focus = HashMap::new();
        focus.insert("program_name".into(), "CBACT01C".into());
        focus.insert("kind".into(), "program".into());
        let resp = chat(
            "how much impact it have in overall program?",
            &[],
            Some(&focus),
            None,
            Some(&store),
            None,
            None,
        );
        assert!(
            resp.answer.contains("Impact analysis for CBACT01C"),
            "answer={}",
            resp.answer
        );
        assert!(!resp.answer.contains("Programs related to"));
        assert_eq!(resp.rag_mode.as_deref(), Some("impact"));
        assert!(resp.answer_blocks.as_ref().is_none_or(|b| b.is_empty()));
    }

    #[test]
    fn impact_followup_uses_history_when_no_focus() {
        let store = sample_store();
        let history = [(
            "assistant".to_string(),
            "Impact analysis for CBACT01C: 2 affected artifact(s).\nTop dependents:\n- STEP05 [jcl_step] (hop 1)"
                .to_string(),
        )];
        let resp = chat(
            "how much impact it have in overall program?",
            &history,
            None,
            None,
            Some(&store),
            None,
            None,
        );
        assert!(
            resp.answer.contains("Impact analysis for CBACT01C"),
            "answer={}",
            resp.answer
        );
        assert!(!resp.answer.contains("Programs related to"));
        assert_eq!(resp.rag_mode.as_deref(), Some("impact"));
    }
}
