use reliq_config::{AppConfig, Environment, load_config};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct SettingsResponse {
    pub environment: String,
    pub application_name: String,
    pub log_level: String,
}

impl From<&AppConfig> for SettingsResponse {
    fn from(config: &AppConfig) -> Self {
        Self {
            environment: config.environment.as_str().to_string(),
            application_name: config.application_name.clone(),
            log_level: config.logging.level.clone(),
        }
    }
}

/// Returns the current application settings.
#[tauri::command]
pub fn get_settings() -> Result<SettingsResponse, String> {
    let environment = resolve_environment();
    let config = load_config(environment).map_err(|error| error.to_string())?;
    Ok(SettingsResponse::from(&config))
}

fn resolve_environment() -> Environment {
    match std::env::var("RELIQ_ENV")
        .ok()
        .and_then(|value| Environment::parse(&value))
    {
        Some(environment) => environment,
        None => Environment::Development,
    }
}
