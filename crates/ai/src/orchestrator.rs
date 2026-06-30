use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::path::Path;

use reliq_workspace::{entities_by_kind, entity_id, EstateQueryEngine, EstateSnapshot, IndexResult, WorkspaceResponse};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::answer_sanitize::sanitize_llm_answer;
use crate::browse_context::{build_focus_context, enrich_question_for_focus, focus_search_terms};
use crate::config::{get_openai_api_key, max_context_chunks, max_regex_matches, CHAT_MODEL};
use crate::graph_retriever::GraphRetriever;
use crate::regex_search::{regex_search_index, suggest_regex_from_question};
use crate::vector_store::load_vector_store;

const SYSTEM_PROMPT: &str = "You are a mainframe codebase expert assistant for COBOL, JCL, DB2, CICS estates.\n\
Answer using ONLY the provided context from vector search, knowledge graph, regex search, and deterministic queries.\n\
Cite specific program names, copybooks, tables, file paths, and line references from context.\n\
Be concise and structured. Never ask the user to provide source files — the retrieval layer already searched the codebase.";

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
}

/// Token stream result from GraphRAG orchestrator (mirrors Python SSE word/token chunks).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatStreamResult {
    pub tokens: Vec<String>,
    pub answer: String,
    pub sources: Vec<ChatSource>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_preview: Option<String>,
}

struct RagContext {
    context: String,
    sources: Vec<ChatSource>,
    enriched_question: String,
}

/// Graph-aware chat — OpenAI RAG when key is set, deterministic fallback otherwise.
pub fn chat(
    message: &str,
    history: &[(String, String)],
    focus: Option<&HashMap<String, String>>,
    workspace: Option<&WorkspaceResponse>,
    store: Option<&EstateSnapshot>,
    root: Option<&Path>,
    index: Option<&IndexResult>,
) -> ChatResponse {
    if get_openai_api_key().is_some() {
        if let (Some(st), Some(root), Some(index)) = (store, root, index) {
            if let Ok(resp) = rag_ask(message, history, focus, st, root, index) {
                return resp;
            }
        }
    }
    deterministic_chat(message, history, focus, workspace, store, root, index)
}

/// Live RAG chat stream — OpenAI SSE token chunks when key is set, word-chunk fallback otherwise.
pub fn chat_stream(
    message: &str,
    history: &[(String, String)],
    focus: Option<&HashMap<String, String>>,
    workspace: Option<&WorkspaceResponse>,
    store: Option<&EstateSnapshot>,
    root: Option<&Path>,
    index: Option<&IndexResult>,
) -> ChatStreamResult {
    if get_openai_api_key().is_some() {
        if let (Some(st), Some(root), Some(index)) = (store, root, index) {
            if let Ok(rag) = build_rag_context(message, focus, st, root, index) {
                let messages = rag_messages(history, &rag);
                if let Some(key) = get_openai_api_key() {
                    let client = reqwest::blocking::Client::new();
                    if let Ok((tokens, answer)) =
                        stream_openai_tokens(&client, &key, &messages)
                    {
                        let answer = sanitize_llm_answer(&answer);
                        return ChatStreamResult {
                            tokens,
                            answer,
                            sources: rag.sources,
                            context_preview: Some(rag.context.chars().take(3000).collect()),
                        };
                    }
                }
            }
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
    }
}

fn build_rag_context(
    question: &str,
    focus: Option<&HashMap<String, String>>,
    store: &EstateSnapshot,
    root: &Path,
    index: &IndexResult,
) -> Result<RagContext, String> {
    let mut sources = Vec::new();
    let mut parts = Vec::new();
    let enriched = enrich_question_for_focus(question, focus);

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

    let graph = GraphRetriever::new(store);
    let mut seed = focus.and_then(|f| graph.seed_from_focus(f));
    if seed.is_none() {
        if let Some(f) = focus {
            let stem = f
                .get("program_name")
                .cloned()
                .or_else(|| {
                    f.get("name")
                        .map(|n| Path::new(n).file_stem().and_then(|s| s.to_str()).unwrap_or(n).to_string())
                })
                .unwrap_or_default()
                .to_uppercase();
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
    let gtext = graph_ctx.to_text();
    if !gtext.is_empty() {
        parts.push(gtext.clone());
        sources.push(ChatSource {
            kind: "graph".into(),
            label: "Knowledge graph".into(),
            detail: gtext.chars().take(300).collect(),
            score: None,
        });
    }

    let vector = load_vector_store(root, Some(index));
    if vector.chunks.is_empty() {
        // Do not build embeddings inline — blocks UI for minutes on large estates.
        parts.push(
            "## Vector index\nNot built yet. Build the knowledge base (POST /estate/build) and ensure OPENAI_KEY is set to pre-build the RAG index.".into(),
        );
    } else {
        let search_q = format!("{} {}", enriched, focus_search_terms(focus));
        let hits = vector.search(search_q.trim(), max_context_chunks())?;
        if !hits.is_empty() {
            parts.push("## Vector search results".into());
            for h in &hits {
                let chunk_type = h
                    .chunk
                    .metadata
                    .get("type")
                    .and_then(|v| v.as_str())
                    .unwrap_or("chunk");
                parts.push(format!("### [{chunk_type}] score={:.3}", h.score));
                parts.push(h.chunk.text.chars().take(1500).collect());
                sources.push(ChatSource {
                    kind: "vector".into(),
                    label: h
                        .chunk
                        .metadata
                        .get("name")
                        .and_then(|v| v.as_str())
                        .unwrap_or(&h.chunk.id)
                        .to_string(),
                    detail: h.chunk.text.chars().take(200).collect(),
                    score: Some(h.score),
                });
            }
        }
    }

    let mut token = suggest_regex_from_question(&enriched);
    if token.is_none() {
        if let Some(f) = focus {
            if let Some(name) = f.get("name") {
                token = name.split('.').next().map(|s| s.to_string());
            }
        }
    }
    if let Some(tok) = token {
        let regex_result = regex_search_index(index, &regex::escape(&tok), max_regex_matches());
        let rctx = regex_result.to_context(20);
        parts.push("## Regex source search".into());
        parts.push(rctx.clone());
        sources.push(ChatSource {
            kind: "regex".into(),
            label: format!("pattern:{tok}"),
            detail: rctx.chars().take(300).collect(),
            score: None,
        });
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
) -> Result<ChatResponse, String> {
    let rag = build_rag_context(question, focus, store, root, index)?;
    let messages = rag_messages(history, &rag);
    let key = get_openai_api_key().ok_or_else(|| "missing key".to_string())?;
    let client = reqwest::blocking::Client::new();

    let body = json!({
        "model": CHAT_MODEL,
        "messages": messages,
        "temperature": 0.2,
        "max_tokens": 1500,
    });
    let resp: Value = client
        .post("https://api.openai.com/v1/chat/completions")
        .bearer_auth(key)
        .json(&body)
        .send()
        .map_err(|e| e.to_string())?
        .json()
        .map_err(|e| e.to_string())?;
    let answer = resp["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or("")
        .to_string();

    let answer = sanitize_llm_answer(&answer);
    Ok(ChatResponse {
        answer,
        sources: rag.sources,
        context_preview: Some(rag.context.chars().take(3000).collect()),
    })
}

fn stream_openai_tokens(
    client: &reqwest::blocking::Client,
    key: &str,
    messages: &[Value],
) -> Result<(Vec<String>, String), String> {
    let body = json!({
        "model": CHAT_MODEL,
        "messages": messages,
        "temperature": 0.2,
        "max_tokens": 1500,
        "stream": true,
    });
    let response = client
        .post("https://api.openai.com/v1/chat/completions")
        .bearer_auth(key)
        .json(&body)
        .send()
        .map_err(|e| e.to_string())?;

    if !response.status().is_success() {
        let status = response.status();
        let err_body = response.text().unwrap_or_default();
        return Err(format!("OpenAI stream error {status}: {err_body}"));
    }

    let reader = BufReader::new(response);
    let mut tokens = Vec::new();
    let mut answer = String::new();
    for line in reader.lines() {
        let line = line.map_err(|e| e.to_string())?;
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Some(payload) = line.strip_prefix("data: ") else {
            continue;
        };
        if payload == "[DONE]" {
            break;
        }
        let chunk: Value = serde_json::from_str(payload).map_err(|e| e.to_string())?;
        if let Some(token) = chunk["choices"][0]["delta"]["content"].as_str() {
            if !token.is_empty() {
                tokens.push(token.to_string());
                answer.push_str(token);
            }
        }
    }
    Ok((tokens, answer))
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
    let lower = message.to_lowercase();
    let mut sources = Vec::new();
    let mut context_parts = Vec::new();

    if let Some(f) = focus {
        if let Some(path) = f.get("path") {
            context_parts.push(format!("Currently open file: {path}"));
        }
        if let (Some(st), Some(root), Some(index)) = (store, root, index) {
            let block = build_focus_context(st, root, index, f);
            if !block.trim().is_empty() {
                context_parts.push(block);
            }
        }
    }

    if let Some(ws) = workspace {
        context_parts.push(format!(
            "Workspace: {} files across {} extensions",
            ws.file_count, ws.extension_count
        ));
    }

    if let Some(st) = store {
        let qe = EstateQueryEngine::new(st);
        let inv = qe.inventory_summary();

        if lower.contains("table") || lower.contains("db2") {
            let tables: Vec<String> = entities_by_kind(st, "table")
                .iter()
                .map(|e| e.name.clone())
                .collect();
            if !tables.is_empty() {
                sources.push(ChatSource {
                    kind: "graph".to_string(),
                    label: "DB2 Tables".to_string(),
                    detail: tables.join(", "),
                    score: None,
                });
                context_parts.push(format!("Tables: {}", tables.join(", ")));
            }
        }

        if lower.contains("copybook") {
            let cpy: Vec<String> = entities_by_kind(st, "copybook")
                .iter()
                .map(|e| e.name.clone())
                .take(20)
                .collect();
            if !cpy.is_empty() {
                sources.push(ChatSource {
                    kind: "graph".to_string(),
                    label: "Copybooks".to_string(),
                    detail: cpy.join(", "),
                    score: None,
                });
            }
        }

        if lower.contains("entry") || lower.contains("start") {
            if let Some(count) = inv.get("entry_points") {
                context_parts.push(format!("Entry points: {count}"));
            }
        }

        if lower.contains("impact") || lower.contains("depend") {
            for word in message.split_whitespace() {
                let upper = word.to_uppercase();
                if upper.len() >= 4 && upper.chars().all(|c| c.is_ascii_alphanumeric()) {
                    if let Some(ent) = st.entities.values().find(|e| e.name == upper) {
                        let impact = qe.impact_of_entity(&ent.kind, &ent.name);
                        if let Some(summary) = impact.get("summary") {
                            context_parts.push(summary.to_string());
                            sources.push(ChatSource {
                                kind: "graph".to_string(),
                                label: ent.name.clone(),
                                detail: format!("{} ({})", ent.kind, ent.id),
                                score: None,
                            });
                            break;
                        }
                    }
                }
            }
        }
    }

    let answer = if context_parts.is_empty() {
        if lower.contains("hello") || lower.contains("hi") {
            "Hello! I'm the RELIQ analysis assistant running on the native Rust backend. Ask about programs, copybooks, tables, dependencies, or entry points in your workspace.".to_string()
        } else {
            format!(
                "I analyzed your question using the knowledge graph. {} entity/entities indexed. \
                 Try asking about specific program names, copybooks, DB2 tables, or entry points. \
                 Set OPENAI_KEY in .env for full RAG chat.",
                store.map(|s| s.entities.len()).unwrap_or(0)
            )
        }
    } else {
        let ctx = context_parts.join("\n");
        if !history.is_empty() {
            format!("Based on the estate knowledge graph:\n{ctx}\n\nRegarding your question: {message}")
        } else {
            format!("Based on the estate knowledge graph:\n{ctx}")
        }
    };

    if sources.is_empty() {
        if let Some(st) = store {
            sources.push(ChatSource {
                kind: "estate".to_string(),
                label: "Knowledge Graph".to_string(),
                detail: json!(st.stats).to_string(),
                score: None,
            });
        }
    }

    ChatResponse {
        context_preview: Some(context_parts.join("\n").chars().take(2000).collect()),
        answer,
        sources,
    }
}
