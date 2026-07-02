mod anthropic;
mod openai_compat;

use reqwest::blocking::Client;
use serde_json::Value;

use crate::settings::{load_ai_settings, AiProvider, AiSettings};

pub fn complete_chat(messages: &[Value]) -> Result<String, String> {
    let settings = load_ai_settings();
    let key = settings
        .effective_api_key()
        .ok_or_else(|| "AI provider not configured".to_string())?;
    let client = Client::new();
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
    let client = Client::new();
    match settings.provider {
        AiProvider::Anthropic => anthropic::stream(&client, &settings, &key, messages),
        _ => openai_compat::stream(&client, &settings, &key, messages),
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
    let client = Client::new();
    openai_compat::embed_batch(&client, &settings, &key, texts)
}

pub fn test_ai_connection(settings: &AiSettings) -> Result<(), String> {
    let key = settings
        .effective_api_key()
        .ok_or_else(|| "API key is required".to_string())?;
    let client = Client::new();
    match settings.provider {
        AiProvider::Anthropic => anthropic::test_connection(&client, settings, &key),
        _ => openai_compat::test_connection(&client, settings, &key),
    }
}
