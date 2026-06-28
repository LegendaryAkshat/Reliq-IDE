use std::time::{SystemTime, UNIX_EPOCH};

/// Generates a prefixed unique identifier based on the current timestamp.
pub fn generate_identifier(prefix: &str) -> String {
    let timestamp = match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => duration.as_nanos(),
        Err(_) => 0,
    };

    format!("{prefix}-{timestamp}")
}
