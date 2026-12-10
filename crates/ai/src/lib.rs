#![allow(clippy::all)]
#![allow(unused)]
//! Graph RAG chat orchestrator — mirrors `rag_engine/`.

mod answer_sanitize;
mod browse_context;
mod claim_verifier;
mod config;
pub mod error;
mod estate_evidence;
mod graph_retriever;
mod index_builder;
pub mod mock;
mod neo4j;
mod orchestrator;
mod project_overview;
pub mod provider;
mod providers;
mod rag_ensure;
mod regex_search;
mod retrieval;
pub mod service;
mod settings;
mod settings_provider;
mod vector_store;

pub use claim_verifier::UnverifiableClaim;
pub use config::{CHAT_MODEL, EMBEDDING_MODEL, rag_cache_dir};
pub use index_builder::{build_lexical_index, build_rag_index, embed_index};
pub use orchestrator::{
    ChatResponse, ChatSource, ChatStreamResult, chat, chat_stream, chat_stream_with_callback,
};
pub use project_overview::{build_project_overview, format_overview_answer, is_overview_query};
pub use rag_ensure::{
    EnsureRagResult, ensure_rag_index, is_rag_building, lexical_index_built,
    rag_status_for_project, semantic_index_built, vector_index_built,
};
pub use retrieval::{
    AnswerBlock, AnswerEvidence, DomainSearchResult, RagMode, RetrievalBundle, build_answer_blocks,
    domain_search, format_domain_answer, format_retrieval_answer, prefers_semantic_retrieval,
    rag_modes_available, retrieve_all,
};
pub use settings::{
    AiProvider, AiSettings, AiSettingsPublic, AiSettingsUpdate, clear_ai_settings,
    get_openai_api_key, is_chat_configured, is_embeddings_configured, load_ai_settings,
    masked_settings, merge_settings_update, save_ai_settings,
};
pub use settings_provider::{SettingsLlmProvider, agent_llm_provider};

pub fn test_ai_connection(settings: &AiSettings) -> Result<(), String> {
    providers::test_ai_connection(settings)
}
