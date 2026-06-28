use thiserror::Error;

/// Errors related to configuration loading and validation.
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("missing required environment variable: {0}")]
    MissingVariable(String),

    #[error("invalid environment variable value for '{name}': {reason}")]
    InvalidValue { name: String, reason: String },

    #[error("unsupported environment: {0}")]
    UnsupportedEnvironment(String),
}
