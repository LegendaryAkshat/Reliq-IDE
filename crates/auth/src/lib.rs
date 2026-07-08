//! Authentication module for RELIQ.

mod error;
mod jwt;
mod license;
mod service;

pub use error::AuthError;
pub use jwt::{JwtConfig, TokenClaims};
pub use license::{LicenseConfig, hash_license_key};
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
        assert!(!AuthService::is_public_path("GET", "/v1/projects/x/workspace"));
    }
}
