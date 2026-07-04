//! Structured logging infrastructure for RELIQ.

mod error;
mod subscriber;

pub use error::LoggingError;
pub use subscriber::init_logging;

#[cfg(test)]
mod tests {
    use reliq_config::{Environment, load_config};

    use super::*;

    #[test]
    fn initializes_logging_for_development() {
        let config = match load_config(Environment::Development) {
            Ok(config) => config,
            Err(error) => panic!("config should load: {error}"),
        };
        let result = init_logging(&config.logging);
        assert!(result.is_ok());
    }
}
