//! Type-safe configuration management for RELIQ.

mod environment;
mod error;
mod hardware;
mod paths;
mod settings;

pub use environment::Environment;
pub use error::ConfigError;
pub use hardware::{HardwareLimits, HardwareTier, file_truncation_notice, hardware_limits};
pub use paths::{
    default_mainframe_workspace, ensure_dir, normalize_register_path, project_data_dir,
    registry_path, reliq_documents_dir,
};
pub use settings::{AppConfig, LoggingConfig};

/// Loads application configuration for the given environment.
pub fn load_config(environment: Environment) -> Result<AppConfig, ConfigError> {
    settings::load(environment)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_development_config() {
        let config = load_config(Environment::Development);
        assert!(config.is_ok());
    }

    #[test]
    fn loads_production_config() {
        let config = load_config(Environment::Production);
        assert!(config.is_ok());
    }
}
