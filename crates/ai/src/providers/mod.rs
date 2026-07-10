mod anthropic;
mod openai_compat;

use std::time::Duration;
use reqwest::blocking::Client;
use serde_json::Value;

use crate::settings::{AiProvider, AiSettings, load_ai_settings};

fn create_client() -> Client {
    Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .unwrap_or_else(|_| Client::new())
}

pub fn complete_chat(messages: &[Value]) -> Result<String, String> {
    let settings = load_ai_settings();
    let key = settings
        .effective_api_key()
        .ok_or_else(|| "AI provider not configured".to_string())?;
    let client = create_client();
    match settings.provider {
        AiProvider::Anthropic => anthropic::complete(&client, &settings, &key, messages),
        _ => openai_compat::complete(&client, &settings, &key, messages),
    }
}

pub fn stream_chat(messages: &[Value]) -> Result<(Vec<String>, String), String> {
    let settings = load_ai_settings();
    let key = settings
        .effective_api_key()
        .ok_or_else(|| "AI provider not configured".to_string())?;
    let client = create_client();
    match settings.provider {
        AiProvider::Anthropic => anthropic::stream(&client, &settings, &key, messages),
        _ => openai_compat::stream(&client, &settings, &key, messages),
    }
}

/// Stream chat tokens from the configured provider, invoking `emit` for each
/// token as it arrives. Returns the full token list, assembled answer, and the
/// number of tokens emitted via the callback.
pub fn stream_chat_with_callback<F>(
    messages: &[Value],
    emit: &mut F,
) -> Result<(Vec<String>, String, usize), String>
where
    F: FnMut(usize, &str),
{
    let settings = load_ai_settings();
    let key = settings
        .effective_api_key()
        .ok_or_else(|| "AI provider not configured".to_string())?;
    let client = create_client();
    match settings.provider {
        AiProvider::Anthropic => {
            anthropic::stream_with_callback(&client, &settings, &key, messages, emit)
        }
        _ => openai_compat::stream_with_callback(&client, &settings, &key, messages, emit),
    }
}

pub fn embed_texts(texts: &[String]) -> Result<Vec<Vec<f32>>, String> {
    let settings = load_ai_settings();
    let key = settings
        .effective_api_key()
        .ok_or_else(|| "AI provider not configured".to_string())?;
    let model = settings
        .embedding_model_name()
        .ok_or_else(|| "Embeddings not available for this provider".to_string())?;
    if settings.provider == AiProvider::Anthropic {
        return Err(format!(
            "Provider {} does not support embeddings; graph search is still available",
            model
        ));
    }
    let client = create_client();
    openai_compat::embed_batch(&client, &settings, &key, texts)
}

pub fn test_ai_connection(settings: &AiSettings) -> Result<(), String> {
    let key = settings
        .effective_api_key()
        .ok_or_else(|| "API key is required".to_string())?;
    let client = create_client();
    match settings.provider {
        AiProvider::Anthropic => anthropic::test_connection(&client, settings, &key),
        _ => openai_compat::test_connection(&client, settings, &key),
    }
}
