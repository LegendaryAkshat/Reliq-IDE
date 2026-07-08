use std::io::{BufRead, BufReader};

use reqwest::blocking::Client;
use serde_json::{Value, json};

use crate::settings::AiSettings;

fn split_system(messages: &[Value]) -> (Option<String>, Vec<Value>) {
    let mut system = None;
    let mut rest = Vec::new();
    for m in messages {
        if m["role"].as_str() == Some("system") {
            system = m["content"].as_str().map(String::from);
        } else {
            rest.push(m.clone());
        }
    }
    (system, rest)
}

pub fn complete(
    client: &Client,
    settings: &AiSettings,
    key: &str,
    messages: &[Value],
) -> Result<String, String> {
    let (system, msgs) = split_system(messages);
    let mut body = json!({
        "model": settings.chat_model,
        "max_tokens": 1500,
        "messages": msgs,
    });
    if let Some(s) = system {
        body["system"] = json!(s);
    }

    let resp: Value = client
        .post(format!(
            "{}/v1/messages",
            settings
                .base_url
                .as_deref()
                .unwrap_or("https://api.anthropic.com")
                .trim_end_matches('/')
        ))
        .header("x-api-key", key)
        .header("anthropic-version", "2023-06-01")
        .header("content-type", "application/json")
        .json(&body)
        .send()
        .map_err(|e| e.to_string())?
        .json()
        .map_err(|e| e.to_string())?;

    if let Some(err) = resp["error"]["message"].as_str() {
        return Err(err.to_string());
    }

    let text = resp["content"]
        .as_array()
        .and_then(|a| a.first())
        .and_then(|b| b["text"].as_str())
        .unwrap_or("");
    Ok(text.to_string())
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

/// Stream chat tokens from Anthropic, invoking `emit` for each token as it arrives.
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
    let (system, msgs) = split_system(messages);
    let mut body = json!({
        "model": settings.chat_model,
        "max_tokens": 1500,
        "stream": true,
        "messages": msgs,
    });
    if let Some(s) = system {
        body["system"] = json!(s);
    }

    let response = client
        .post(format!(
            "{}/v1/messages",
            settings
                .base_url
                .as_deref()
                .unwrap_or("https://api.anthropic.com")
                .trim_end_matches('/')
        ))
        .header("x-api-key", key)
        .header("anthropic-version", "2023-06-01")
        .header("content-type", "application/json")
        .json(&body)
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
        return Err(format!("Anthropic API error {status}: {err_body}"));
    }

    let reader = BufReader::new(response);
    let mut tokens = Vec::new();
    let mut answer = String::new();
    let mut emitted = 0usize;
    for line in reader.lines() {
        let line = line.map_err(|e| e.to_string())?;
        let line = line.trim();
        if !line.starts_with("data: ") {
            continue;
        }
        let payload = &line[6..];
        let chunk: Value = serde_json::from_str(payload).map_err(|e| e.to_string())?;
        if chunk["type"].as_str() == Some("content_block_delta")
            && let Some(text) = chunk["delta"]["text"].as_str()
            && !text.is_empty()
        {
            tokens.push(text.to_string());
            answer.push_str(text);
            emit(emitted, text);
            emitted += 1;
        }
    }
    Ok((tokens, answer, emitted))
}

pub fn test_connection(client: &Client, settings: &AiSettings, key: &str) -> Result<(), String> {
    let messages = [json!({"role": "user", "content": "Reply with exactly: OK"})];
    let answer = complete(client, settings, key, &messages)?;
    if answer.trim().is_empty() {
        return Err("Empty response from Anthropic".to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn split_system_moves_system_to_top_level() {
        let messages = [
            json!({"role": "system", "content": "You are helpful"}),
            json!({"role": "user", "content": "Hi"}),
        ];
        let (system, rest) = split_system(&messages);
        assert_eq!(system.as_deref(), Some("You are helpful"));
        assert_eq!(rest.len(), 1);
        assert_eq!(rest[0]["role"], "user");
    }

    #[test]
    fn anthropic_body_shape() {
        let messages = [
            json!({"role": "system", "content": "sys"}),
            json!({"role": "user", "content": "q"}),
        ];
        let (system, msgs) = split_system(&messages);
        let mut body = json!({
            "model": "claude-3-5-haiku-latest",
            "max_tokens": 1500,
            "messages": msgs,
        });
        if let Some(s) = system {
            body["system"] = json!(s);
        }
        assert_eq!(body["system"], "sys");
        assert_eq!(body["messages"].as_array().unwrap().len(), 1);
        assert!(body.get("stream").is_none());
    }
}
