//! Persisted AI provider configuration with environment overrides.

use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AiProvider {
    #[default]
    #[serde(rename = "openai", alias = "open_ai")]
    OpenAi,
    Anthropic,
    #[serde(rename = "openrouter", alias = "open_router")]
    OpenRouter,
    #[serde(rename = "azure_openai", alias = "azure_open_ai")]
    AzureOpenAi,
    Custom,
}

impl AiProvider {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::OpenAi => "openai",
            Self::Anthropic => "anthropic",
            Self::OpenRouter => "openrouter",
            Self::AzureOpenAi => "azure_openai",
            Self::Custom => "custom",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::OpenAi => "OpenAI",
            Self::Anthropic => "Anthropic",
            Self::OpenRouter => "OpenRouter",
            Self::AzureOpenAi => "Azure OpenAI",
            Self::Custom => "Custom (OpenAI-compatible)",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "anthropic" | "claude" => Self::Anthropic,
            "openrouter" => Self::OpenRouter,
            "azure" | "azure_openai" => Self::AzureOpenAi,
            "custom" => Self::Custom,
            _ => Self::OpenAi,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiSettings {
    #[serde(default)]
    pub provider: AiProvider,
    #[serde(default)]
    pub api_key: String,
    #[serde(default = "default_chat_model")]
    pub chat_model: String,
    #[serde(default)]
    pub embedding_model: Option<String>,
    #[serde(default)]
    pub base_url: Option<String>,
    #[serde(default)]
    pub azure_deployment: Option<String>,
}

fn default_chat_model() -> String {
    "gpt-4o-mini".to_string()
}

impl Default for AiSettings {
    fn default() -> Self {
        let mut s = Self {
            provider: AiProvider::OpenAi,
            api_key: String::new(),
            chat_model: default_chat_model(),
            embedding_model: Some("text-embedding-3-small".to_string()),
            base_url: None,
            azure_deployment: None,
        };
        s.apply_provider_defaults();
        s
    }
}

impl AiSettings {
    pub fn apply_provider_defaults(&mut self) {
        match self.provider {
            AiProvider::OpenAi => {
                self.chat_model = "gpt-4o-mini".to_string();
                self.embedding_model = Some("text-embedding-3-small".to_string());
                self.base_url = Some("https://api.openai.com/v1".to_string());
            }
            AiProvider::OpenRouter => {
                self.chat_model = "openai/gpt-4o-mini".to_string();
                self.embedding_model = Some("openai/text-embedding-3-small".to_string());
                self.base_url = Some("https://openrouter.ai/api/v1".to_string());
            }
            AiProvider::Anthropic => {
                self.chat_model = "claude-3-5-haiku-latest".to_string();
                self.embedding_model = None;
                self.base_url = Some("https://api.anthropic.com".to_string());
            }
            AiProvider::AzureOpenAi => {
                if self.embedding_model.is_none() {
                    self.embedding_model = Some("text-embedding-3-small".to_string());
                }
            }
            AiProvider::Custom => {}
        }
    }

    pub fn effective_api_key(&self) -> Option<String> {
        if !self.api_key.trim().is_empty() {
            return Some(self.api_key.trim().to_string());
        }
        None
    }

    pub fn chat_base_url(&self) -> String {
        match self.provider {
            AiProvider::AzureOpenAi => {
                let base = self
                    .base_url
                    .as_deref()
                    .unwrap_or("")
                    .trim_end_matches('/')
                    .to_string();
                let deployment = self
                    .azure_deployment
                    .as_deref()
                    .or(Some(self.chat_model.as_str()))
                    .unwrap_or("gpt-4o-mini");
                format!("{base}/openai/deployments/{deployment}")
            }
            _ => self
                .base_url
                .clone()
                .unwrap_or_else(|| "https://api.openai.com/v1".to_string())
                .trim_end_matches('/')
                .to_string(),
        }
    }

    pub fn embeddings_base_url(&self) -> String {
        if self.provider == AiProvider::AzureOpenAi {
            let base = self
                .base_url
                .as_deref()
                .unwrap_or("")
                .trim_end_matches('/')
                .to_string();
            let deployment = self
                .embedding_model
                .as_deref()
                .unwrap_or("text-embedding-3-small");
            format!("{base}/openai/deployments/{deployment}")
        } else {
            self.chat_base_url()
        }
    }

    pub fn embedding_model_name(&self) -> Option<String> {
        self.embedding_model.clone()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiSettingsPublic {
    pub provider: AiProvider,
    pub provider_label: String,
    pub api_key_masked: String,
    pub api_key_set: bool,
    pub chat_model: String,
    pub embedding_model: Option<String>,
    pub base_url: Option<String>,
    pub azure_deployment: Option<String>,
    pub configured: bool,
    pub embeddings_available: bool,
}

static CACHE: OnceLock<Mutex<Option<AiSettings>>> = OnceLock::new();

fn cache() -> &'static Mutex<Option<AiSettings>> {
    CACHE.get_or_init(|| Mutex::new(None))
}

fn settings_path() -> PathBuf {
    if let Ok(p) = std::env::var("RELIQ_APP_DATA") {
        return PathBuf::from(p).join("reliq").join("ai_settings.json");
    }
    std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .map(|h| PathBuf::from(h).join(".reliq").join("ai_settings.json"))
        .unwrap_or_else(|_| PathBuf::from(".reliq").join("ai_settings.json"))
}

fn load_env_override() -> Option<AiSettings> {
    if let Ok(key) = std::env::var("OPENAI_KEY").or_else(|_| std::env::var("OPENAI_API_KEY"))
        && !key.trim().is_empty()
    {
        let mut s = AiSettings {
            provider: AiProvider::OpenAi,
            api_key: key.trim().to_string(),
            ..Default::default()
        };
        s.apply_provider_defaults();
        return Some(s);
    }
    if let Ok(key) = std::env::var("ANTHROPIC_API_KEY")
        && !key.trim().is_empty()
    {
        let mut s = AiSettings {
            provider: AiProvider::Anthropic,
            api_key: key.trim().to_string(),
            ..Default::default()
        };
        s.apply_provider_defaults();
        return Some(s);
    }
    if let Ok(key) = std::env::var("OPENROUTER_API_KEY")
        && !key.trim().is_empty()
    {
        let mut s = AiSettings {
            provider: AiProvider::OpenRouter,
            api_key: key.trim().to_string(),
            ..Default::default()
        };
        s.apply_provider_defaults();
        return Some(s);
    }
    None
}

fn load_from_disk() -> AiSettings {
    let path = settings_path();
    if path.is_file()
        && let Ok(content) = std::fs::read_to_string(&path)
        && let Ok(mut s) = serde_json::from_str::<AiSettings>(&content)
    {
        if s.embedding_model.is_none() && s.provider != AiProvider::Anthropic {
            s.embedding_model = Some("text-embedding-3-small".to_string());
        }
        return s;
    }
    AiSettings::default()
}

pub fn load_ai_settings() -> AiSettings {
    if let Ok(guard) = cache().lock()
        && let Some(s) = guard.as_ref()
    {
        return s.clone();
    }
    let settings = load_env_override().unwrap_or_else(load_from_disk);
    if let Ok(mut guard) = cache().lock() {
        *guard = Some(settings.clone());
    }
    settings
}

pub fn save_ai_settings(mut settings: AiSettings) -> Result<(), String> {
    if settings.chat_model.trim().is_empty() {
        settings.apply_provider_defaults();
    }
    let path = settings_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
    std::fs::write(&path, json).map_err(|e| e.to_string())?;
    if let Ok(mut guard) = cache().lock() {
        *guard = Some(settings);
    }
    Ok(())
}

pub fn clear_ai_settings() -> Result<(), String> {
    let path = settings_path();
    if path.is_file() {
        std::fs::remove_file(&path).map_err(|e| e.to_string())?;
    }
    if let Ok(mut guard) = cache().lock() {
        *guard = None;
    }
    Ok(())
}

fn mask_key(key: &str) -> String {
    let k = key.trim();
    if k.is_empty() {
        return String::new();
    }
    if k.len() <= 4 {
        return "••••".to_string();
    }
    format!("••••{}", &k[k.len() - 4..])
}

pub fn is_chat_configured() -> bool {
    load_ai_settings().effective_api_key().is_some()
}

pub fn is_embeddings_configured() -> bool {
    let s = load_ai_settings();
    s.effective_api_key().is_some() && s.embedding_model.is_some()
}

pub fn masked_settings() -> AiSettingsPublic {
    let s = load_ai_settings();
    let configured = s.effective_api_key().is_some();
    AiSettingsPublic {
        provider: s.provider,
        provider_label: s.provider.label().to_string(),
        api_key_masked: mask_key(&s.api_key),
        api_key_set: !s.api_key.trim().is_empty(),
        chat_model: s.chat_model.clone(),
        embedding_model: s.embedding_model.clone(),
        base_url: s.base_url.clone(),
        azure_deployment: s.azure_deployment.clone(),
        configured,
        embeddings_available: configured && s.embedding_model.is_some(),
    }
}

/// Backward-compatible helper.
pub fn get_openai_api_key() -> Option<String> {
    let s = load_ai_settings();
    if s.provider == AiProvider::OpenAi || s.provider == AiProvider::OpenRouter {
        return s.effective_api_key();
    }
    if load_env_override().is_some() {
        return load_ai_settings().effective_api_key();
    }
    s.effective_api_key()
}

#[derive(Debug, Clone, Deserialize)]
pub struct AiSettingsUpdate {
    pub provider: Option<String>,
    pub api_key: Option<String>,
    pub chat_model: Option<String>,
    pub embedding_model: Option<String>,
    pub base_url: Option<String>,
    pub azure_deployment: Option<String>,
    pub clear_key: Option<bool>,
}

pub fn merge_settings_update(update: AiSettingsUpdate) -> Result<AiSettings, String> {
    let mut s = load_ai_settings();
    if update.clear_key == Some(true) {
        s.api_key.clear();
    }
    if let Some(p) = update.provider {
        s.provider = AiProvider::from_str(&p);
        s.apply_provider_defaults();
    }
    if let Some(key) = update.api_key {
        let trimmed = key.trim();
        if !trimmed.is_empty() && !trimmed.starts_with('•') {
            s.api_key = trimmed.to_string();
        }
    }
    if let Some(m) = update.chat_model
        && !m.trim().is_empty()
    {
        s.chat_model = m.trim().to_string();
    }
    if let Some(m) = update.embedding_model {
        let t = m.trim();
        s.embedding_model = if t.is_empty() {
            None
        } else {
            Some(t.to_string())
        };
    }
    if let Some(u) = update.base_url {
        let t = u.trim();
        s.base_url = if t.is_empty() {
            None
        } else {
            Some(t.to_string())
        };
    }
    if let Some(d) = update.azure_deployment {
        let t = d.trim();
        s.azure_deployment = if t.is_empty() {
            None
        } else {
            Some(t.to_string())
        };
    }
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_defaults_openai() {
        let mut s = AiSettings::default();
        s.apply_provider_defaults();
        assert_eq!(s.chat_model, "gpt-4o-mini");
        assert!(s.embedding_model.is_some());
    }

    #[test]
    fn mask_key_shows_suffix() {
        assert_eq!(mask_key("sk-test1234"), "••••1234");
    }

    #[test]
    fn anthropic_no_embeddings() {
        let mut s = AiSettings::default();
        s.provider = AiProvider::Anthropic;
        s.apply_provider_defaults();
        assert!(s.embedding_model.is_none());
    }

    #[test]
    fn settings_json_roundtrip() {
        let mut s = AiSettings::default();
        s.api_key = "sk-roundtrip-key".into();
        s.provider = AiProvider::OpenRouter;
        s.apply_provider_defaults();
        let json = serde_json::to_string(&s).expect("serialize");
        let back: AiSettings = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back.api_key, "sk-roundtrip-key");
        assert_eq!(back.provider, AiProvider::OpenRouter);
        assert_eq!(back.chat_model, "openai/gpt-4o-mini");
    }

    #[test]
    fn masked_settings_hides_full_key() {
        let mut s = AiSettings::default();
        s.api_key = "sk-secret1234".into();
        let masked = mask_key(&s.api_key);
        assert_eq!(masked, "••••1234");
        assert!(!masked.contains("secret"));
    }

    #[test]
    fn chat_base_urls_per_preset() {
        let mut openai = AiSettings::default();
        openai.apply_provider_defaults();
        assert_eq!(openai.chat_base_url(), "https://api.openai.com/v1");

        let mut router = AiSettings::default();
        router.provider = AiProvider::OpenRouter;
        router.apply_provider_defaults();
        assert_eq!(router.chat_base_url(), "https://openrouter.ai/api/v1");

        let mut anthropic = AiSettings::default();
        anthropic.provider = AiProvider::Anthropic;
        anthropic.apply_provider_defaults();
        assert_eq!(anthropic.chat_base_url(), "https://api.anthropic.com");

        let mut azure = AiSettings::default();
        azure.provider = AiProvider::AzureOpenAi;
        azure.base_url = Some("https://myresource.openai.azure.com".into());
        azure.azure_deployment = Some("my-gpt".into());
        assert_eq!(
            azure.chat_base_url(),
            "https://myresource.openai.azure.com/openai/deployments/my-gpt"
        );

        let mut custom = AiSettings::default();
        custom.provider = AiProvider::Custom;
        custom.base_url = Some("http://localhost:11434/v1".into());
        assert_eq!(custom.chat_base_url(), "http://localhost:11434/v1");
    }

    #[test]
    fn merge_update_preserves_masked_key() {
        let before = load_ai_settings();
        let update = AiSettingsUpdate {
            provider: None,
            api_key: Some("••••xxxx".into()),
            chat_model: None,
            embedding_model: None,
            base_url: None,
            azure_deployment: None,
            clear_key: None,
        };
        let merged = merge_settings_update(update).expect("merge");
        assert_eq!(merged.api_key, before.api_key);
    }

    #[test]
    fn provider_deserialization_compatibility() {
        let cases = [
            (r#"{"provider":"open_ai","api_key":""}"#, AiProvider::OpenAi),
            (r#"{"provider":"openai","api_key":""}"#, AiProvider::OpenAi),
            (
                r#"{"provider":"open_router","api_key":""}"#,
                AiProvider::OpenRouter,
            ),
            (
                r#"{"provider":"openrouter","api_key":""}"#,
                AiProvider::OpenRouter,
            ),
            (
                r#"{"provider":"azure_open_ai","api_key":""}"#,
                AiProvider::AzureOpenAi,
            ),
            (
                r#"{"provider":"azure_openai","api_key":""}"#,
                AiProvider::AzureOpenAi,
            ),
        ];
        for (json_str, expected) in cases {
            let parsed: AiSettings = serde_json::from_str(json_str).expect("deserialize");
            assert_eq!(parsed.provider, expected, "Failed for: {}", json_str);
        }
    }
}
