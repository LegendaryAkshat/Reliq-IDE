use reliq_config::LoggingConfig;
use tracing_subscriber::{EnvFilter, fmt};

use crate::LoggingError;

/// Initializes the global tracing subscriber with the provided configuration.
pub fn init_logging(config: &LoggingConfig) -> Result<(), LoggingError> {
    let filter = EnvFilter::try_new(&config.level).map_err(|error| {
        LoggingError::InitializationFailed(format!("invalid log level filter: {error}"))
    })?;

    let subscriber = fmt()
        .with_env_filter(filter)
        .with_target(true)
        .with_thread_ids(false)
        .with_file(false)
        .with_line_number(false);

    if config.structured {
        subscriber.json().try_init().map_err(|error| {
            LoggingError::InitializationFailed(format!("structured subscriber failed: {error}"))
        })?;
    } else {
        subscriber.compact().try_init().map_err(|error| {
            LoggingError::InitializationFailed(format!("compact subscriber failed: {error}"))
        })?;
    }

    Ok(())
}
