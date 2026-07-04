#![allow(clippy::all)]
#![allow(unused)]
//! Graph RAG chat orchestrator — mirrors `rag_engine/`.

pub mod provider;
pub mod mock;
pub mod error;
pub mod service;
mod answer_sanitize;
mod browse_context;
mod config;
mod graph_retriever;
mod index_builder;
mod neo4j;
mod orchestrator;
mod project_overview;
mod providers;
mod rag_ensure;
mod regex_search;
mod retrieval;
mod settings;
mod vector_store;

pub use config::{rag_cache_dir, EMBEDDING_MODEL, CHAT_MODEL};
pub use index_builder::{build_lexical_index, build_rag_index, embed_index};
pub use orchestrator::{chat, chat_stream, ChatResponse, ChatSource, ChatStreamResult};
pub use rag_ensure::{
    ensure_rag_index, is_rag_building, lexical_index_built, rag_status_for_project, semantic_index_built,
    vector_index_built, EnsureRagResult,
};
pub use project_overview::{build_project_overview, format_overview_answer, is_overview_query};
pub use retrieval::{
    build_answer_blocks, domain_search, format_domain_answer, format_retrieval_answer, prefers_semantic_retrieval,
    rag_modes_available, retrieve_all, AnswerBlock, AnswerEvidence, DomainSearchResult, RagMode, RetrievalBundle,
};
pub use settings::{
    clear_ai_settings, get_openai_api_key, is_chat_configured, is_embeddings_configured,
    load_ai_settings, masked_settings, merge_settings_update, save_ai_settings,
    AiProvider, AiSettings, AiSettingsPublic, AiSettingsUpdate,
};

pub fn test_ai_connection(settings: &AiSettings) -> Result<(), String> {
    providers::test_ai_connection(settings)
}