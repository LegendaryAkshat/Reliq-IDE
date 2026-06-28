//! Authentication module for RELIQ.

mod error;
mod service;

pub use error::AuthError;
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
}
