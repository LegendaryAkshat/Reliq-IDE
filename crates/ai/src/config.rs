//! RAG configuration — mirrors `rag_engine/config.py`.

use std::path::PathBuf;
use std::sync::OnceLock;

use std::collections::HashMap;

pub const EMBEDDING_MODEL: &str = "text-embedding-3-small";
pub const CHAT_MODEL: &str = "gpt-4o-mini";
pub const MAX_GRAPH_HOPS: usize = 2;

pub fn max_context_chunks() -> usize {
    reliq_config::hardware_limits().max_context_chunks
}

pub fn max_regex_matches() -> usize {
    reliq_config::hardware_limits().max_regex_matches
}

static ENV_LOADED: OnceLock<()> = OnceLock::new();

fn ensure_env() {
    ENV_LOADED.get_or_init(|| {
        let _ = dotenvy::dotenv();
        if let Ok(cwd) = std::env::current_dir() {
            let _ = dotenvy::from_filename(cwd.join(".env"));
            if let Some(parent) = cwd.parent() {
                let _ = dotenvy::from_filename(parent.join(".env"));
            }
        }
    });
}

pub fn get_openai_api_key() -> Option<String> {
    ensure_env();
    std::env::var("OPENAI_KEY")
        .or_else(|_| std::env::var("OPENAI_API_KEY"))
        .ok()
        .map(|k| k.trim().to_string())
        .filter(|k| !k.is_empty())
}

pub fn rag_cache_dir(root: &std::path::Path) -> PathBuf {
    reliq_config::project_data_dir(root)
}

pub fn get_neo4j_config() -> HashMap<String, String> {
    ensure_env();
    let mut cfg = HashMap::new();
    cfg.insert(
        "uri".into(),
        std::env::var("NEO4J_URI").unwrap_or_default().trim().to_string(),
    );
    cfg.insert(
        "user".into(),
        std::env::var("NEO4J_USER")
            .unwrap_or_else(|_| "neo4j".into())
            .trim()
            .to_string(),
    );
    cfg.insert(
        "password".into(),
        std::env::var("NEO4J_PASSWORD")
            .unwrap_or_default()
            .trim()
            .to_string(),
    );
    cfg
}
