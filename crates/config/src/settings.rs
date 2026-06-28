use crate::{ConfigError, Environment};
use serde::{Deserialize, Serialize};

/// Application-wide configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub environment: Environment,
    pub application_name: String,
    pub logging: LoggingConfig,
}

/// Logging configuration settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    pub level: String,
    pub structured: bool,
}

pub(crate) fn load(environment: Environment) -> Result<AppConfig, ConfigError> {
    let log_level = match std::env::var("RELIQ_LOG_LEVEL") {
        Ok(level) => level,
        Err(_) => match environment {
            Environment::Development => "debug".to_string(),
            Environment::Testing => "info".to_string(),
            Environment::Production => "warn".to_string(),
        },
    };

    validate_log_level(&log_level)?;

    Ok(AppConfig {
        environment,
        application_name: String::from("RELIQ"),
        logging: LoggingConfig {
            level: log_level,
            structured: matches!(environment, Environment::Production),
        },
    })
}

fn validate_log_level(level: &str) -> Result<(), ConfigError> {
    let valid = ["trace", "debug", "info", "warn", "error"];
    if valid.contains(&level.to_lowercase().as_str()) {
        Ok(())
    } else {
        Err(ConfigError::InvalidValue {
            name: String::from("RELIQ_LOG_LEVEL"),
            reason: format!("expected one of: {}", valid.join(", ")),
        })
    }
}
