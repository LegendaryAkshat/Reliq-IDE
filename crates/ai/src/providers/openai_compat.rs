use std::io::{BufRead, BufReader};

use reqwest::blocking::Client;
use serde_json::{Value, json};

use crate::settings::{AiProvider, AiSettings};

pub fn chat_url(settings: &AiSettings) -> String {
    let base = settings.chat_base_url();
    if settings.provider == AiProvider::AzureOpenAi {
        format!("{base}/chat/completions?api-version=2024-02-01")
    } else {
        format!("{base}/chat/completions")
    }
}

pub fn embeddings_url(settings: &AiSettings) -> String {
    let base = settings.embeddings_base_url();
    if settings.provider == AiProvider::AzureOpenAi {
        format!("{base}/embeddings?api-version=2024-02-01")
    } else {
        format!("{base}/embeddings")
    }
}

fn apply_auth(
    req: reqwest::blocking::RequestBuilder,
    settings: &AiSettings,
    key: &str,
) -> reqwest::blocking::RequestBuilder {
    let mut r = req;
    if settings.provider == AiProvider::AzureOpenAi {
        r = r.header("api-key", key);
    } else {
        r = r.bearer_auth(key);
    }
    if settings.provider == AiProvider::OpenRouter {
        r = r
            .header("HTTP-Referer", "https://reliq.dev")
            .header("X-Title", "Reliq IDE");
    }
    r
}

pub fn complete(
    client: &Client,
    settings: &AiSettings,
    key: &str,
    messages: &[Value],
) -> Result<String, String> {
    let body = json!({
        "model": settings.chat_model,
        "messages": messages,
        "temperature": 0.2,
        "max_tokens": 1500,
    });
    let resp: Value = apply_auth(client.post(chat_url(settings)).json(&body), settings, key)
        .send()
        .map_err(|e| e.to_string())?
        .json()
        .map_err(|e| e.to_string())?;

    if let Some(err) = resp["error"]["message"].as_str() {
        return Err(err.to_string());
    }

    Ok(resp["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or("")
        .to_string())
}

pub fn stream(
    client: &Client,
    settings: &AiSettings,
    key: &str,
    messages: &[Value],
) -> Result<(Vec<String>, String), String> {
    stream_with_callback(client, settings, key, messages, &mut |_, _| {})
        .map(|(tokens, answer, _)| (tokens, answer))
}

/// Stream chat tokens from an OpenAI-compatible endpoint, invoking `emit` for
/// each token as it arrives. Returns the full token list, assembled answer, and
/// the number of tokens emitted via the callback (for diagnostics).
pub fn stream_with_callback<F>(
    client: &Client,
    settings: &AiSettings,
    key: &str,
    messages: &[Value],
    emit: &mut F,
) -> Result<(Vec<String>, String, usize), String>
where
    F: FnMut(usize, &str),
{
    let body = json!({
        "model": settings.chat_model,
        "messages": messages,
        "temperature": 0.2,
        "max_tokens": 1500,
        "stream": true,
    });
    let response = apply_auth(client.post(chat_url(settings)).json(&body), settings, key)
        .send()
        .map_err(|e| e.to_string())?;

    if !response.status().is_success() {
        let status = response.status();
        let err_body = response.text().unwrap_or_default();
        if let Ok(v) = serde_json::from_str::<Value>(&err_body)
            && let Some(msg) = v["error"]["message"].as_str()
        {
            return Err(msg.to_string());
        }
        return Err(format!("Chat API error {status}: {err_body}"));
    }

    let reader = BufReader::new(response);
    let mut tokens = Vec::new();
    let mut answer = String::new();
    let mut emitted = 0usize;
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
        if let Some(token) = chunk["choices"][0]["delta"]["content"].as_str()
            && !token.is_empty()
        {
            tokens.push(token.to_string());
            answer.push_str(token);
            emit(emitted, token);
            emitted += 1;
        }
    }
    Ok((tokens, answer, emitted))
}

pub fn embed_batch(
    client: &Client,
    settings: &AiSettings,
    key: &str,
    texts: &[String],
) -> Result<Vec<Vec<f32>>, String> {
    let model = settings
        .embedding_model_name()
        .ok_or_else(|| "No embedding model configured".to_string())?;
    let body = json!({
        "model": model,
        "input": texts,
    });
    let resp: Value = apply_auth(
        client.post(embeddings_url(settings)).json(&body),
        settings,
        key,
    )
    .send()
    .map_err(|e| e.to_string())?
    .json()
    .map_err(|e| e.to_string())?;

    if let Some(err) = resp["error"]["message"].as_str() {
        return Err(err.to_string());
    }

    let data = resp["data"]
        .as_array()
        .ok_or_else(|| "invalid embedding response".to_string())?;
    let mut out = Vec::new();
    for item in data {
        let emb: Vec<f32> = item["embedding"]
            .as_array()
            .ok_or_else(|| "missing embedding".to_string())?
            .iter()
            .filter_map(|v| v.as_f64().map(|f| f as f32))
            .collect();
        out.push(emb);
    }
    Ok(out)
}

pub fn test_connection(client: &Client, settings: &AiSettings, key: &str) -> Result<(), String> {
    let messages = [json!({"role": "user", "content": "Reply with exactly: OK"})];
    let answer = complete(client, settings, key, &messages)?;
    if answer.trim().is_empty() {
        return Err("Empty response from provider".to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::AiProvider;

    #[test]
    fn chat_url_openai() {
        let mut s = AiSettings::default();
        s.apply_provider_defaults();
        assert_eq!(chat_url(&s), "https://api.openai.com/v1/chat/completions");
    }

    #[test]
    fn chat_url_azure_includes_api_version() {
        let mut s = AiSettings::default();
        s.provider = AiProvider::AzureOpenAi;
        s.base_url = Some("https://example.openai.azure.com".into());
        s.azure_deployment = Some("gpt-4o".into());
        assert!(chat_url(&s).contains("api-version=2024-02-01"));
        assert!(chat_url(&s).contains("/openai/deployments/gpt-4o/chat/completions"));
    }

    #[test]
    fn embeddings_url_openrouter() {
        let mut s = AiSettings::default();
        s.provider = AiProvider::OpenRouter;
        s.apply_provider_defaults();
        assert_eq!(
            embeddings_url(&s),
            "https://openrouter.ai/api/v1/embeddings"
        );
    }
}
