use thiserror::Error;

/// Errors originating from authentication operations.
#[derive(Debug, Error)]
pub enum AuthError {
    #[error("authentication failed: {0}")]
    AuthenticationFailed(String),
    #[error("invalid or expired token: {0}")]
    TokenInvalid(String),
    #[error("failed to issue token: {0}")]
    TokenIssueFailed(String),
    #[error("JWT secret missing or too short (set RELIQ_JWT_SECRET)")]
    JwtSecretMissing,
    #[error("invalid license key")]
    LicenseInvalid,
    #[error("authorization required")]
    Unauthorized,
    #[error("forbidden: {0}")]
    Forbidden(String),
}
