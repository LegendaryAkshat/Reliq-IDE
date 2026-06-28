use thiserror::Error;

/// Errors originating from authentication operations.
#[derive(Debug, Error)]
pub enum AuthError {
    #[error("authentication failed: {0}")]
    AuthenticationFailed(String),
}
