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
use crate::config::is_chat_configured;
use crate::project_overview::{format_overview_answer, is_overview_query};
use crate::providers;
use crate::retrieval::{AnswerBlock, RetrievalHit, domain_search, retrieve_all};

const SYSTEM_PROMPT: &str = "You are a mainframe codebase expert assistant for COBOL, JCL, DB2, CICS estates.\n\
Answer using ONLY the provided context from vector search, knowledge graph, regex search, and deterministic queries.\n\
Cite specific program names, copybooks, tables, file paths, and line references from context.\n\
Be concise and structured. Never ask the user to provide source files — the retrieval layer already searched the codebase.";

static IMPACT_QUERY_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b(impact|dependenc(?:y|ies)|depends?)\b").unwrap());

static GREETING_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^\s*(hello|hi|hey|howdy)\b").unwrap());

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
}

struct RagContext {
    context: String,
    sources: Vec<ChatSource>,
    enriched_question: String,
    rag_mode: String,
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
    if is_chat_configured()
        && let (Some(st), Some(root), Some(index)) = (store, root, index)
        && let Ok(rag) = build_rag_context(message, focus, st, root, index, workspace)
    {
        let messages = rag_messages(history, &rag);
        if let Ok((tokens, answer)) = providers::stream_chat(&messages) {
            let answer = sanitize_llm_answer(&answer);
            return ChatStreamResult {
                tokens,
                answer,
                sources: rag.sources,
                context_preview: Some(rag.context.chars().take(3000).collect()),
                rag_mode: Some(rag.rag_mode),
                answer_blocks: None,
            };
        }
    }
    let resp = deterministic_chat(message, history, focus, workspace, store, root, index);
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
    }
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
    if is_chat_configured()
        && let (Some(st), Some(root), Some(index)) = (store, root, index)
        && let Ok(rag) = build_rag_context(message, focus, st, root, index, workspace)
    {
        let messages = rag_messages(history, &rag);
        if let Ok((tokens, answer, _)) =
            providers::stream_chat_with_callback(&messages, emit_token)
        {
            let answer = sanitize_llm_answer(&answer);
            return ChatStreamResult {
                tokens,
                answer,
                sources: rag.sources,
                context_preview: Some(rag.context.chars().take(3000).collect()),
                rag_mode: Some(rag.rag_mode),
                answer_blocks: None,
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
    if !bundle.context_block.is_empty() {
        parts.push(bundle.context_block.clone());
    }
    sources.extend(hits_to_sources(&bundle.hits));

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
            "llm".into()
        } else {
            bundle.mode.as_str().into()
        },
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
    let messages = rag_messages(history, &rag);
    let answer = providers::complete_chat(&messages)?;
    let answer = sanitize_llm_answer(&answer);
    Ok(ChatResponse {
        answer,
        sources: rag.sources,
        context_preview: Some(rag.context.chars().take(3000).collect()),
        rag_mode: Some(rag.rag_mode),
        answer_blocks: None,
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
    let _ = history;
    let mut sources = Vec::new();
    let mut extra_lines = Vec::new();
    let mut rag_mode = Some("graph".to_string());

    if let (Some(st), Some(root), Some(index)) = (store, root, index) {
        let domain = domain_search(message, focus, st, root, index, workspace);
        let bundle = domain.bundle;
        rag_mode = Some(bundle.mode.as_str().to_string());
        let answer_blocks = if is_overview_query(message) || bundle.hits.is_empty() {
            None
        } else {
            Some(domain.answer_blocks)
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
            format!(
                "I searched the knowledge graph but found no strong matches for your question. \
                 {} entities indexed — try specific program names or domain terms like interest, eligibility, or copybooks.",
                st.entities.len()
            )
        };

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
            answer,
            sources,
            rag_mode,
            answer_blocks,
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
