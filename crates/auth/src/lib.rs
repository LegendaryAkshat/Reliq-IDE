//! Authentication module for RELIQ.
//!
//! ## CORS
//! The HTTP server (`apps/server`) reads `RELIQ_CORS_ORIGIN`:
//! - unset / `*` — allow any origin (dev-friendly; avoid in production)
//! - comma-separated origins — allow only those origins
//!
//! Production deployments should set an explicit origin list.

mod audit;
mod error;
mod jwt;
mod license;
mod rbac;
mod service;

pub use audit::{
    AuditEvent, OidcStatus, append_event, enforce_oidc_stub, list_events, oidc_status,
};
pub use error::AuthError;
pub use jwt::{JwtConfig, TokenClaims};
pub use license::{LicenseConfig, hash_license_key};
pub use rbac::{Role, require_role, role_from_claims};
pub use service::AuthService;

/// Creates a new authentication service instance.
pub fn create_service() -> AuthService {
    AuthService::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_auth_service() {
        let service = create_service();
        assert_eq!(service.status(), "ready");
    }

    #[test]
    fn public_paths_skip_auth() {
        assert!(AuthService::is_public_path("GET", "/health"));
        assert!(AuthService::is_public_path("POST", "/v1/auth/token"));
        assert!(!AuthService::is_public_path(
            "GET",
            "/v1/projects/x/workspace"
        ));
    }
}
