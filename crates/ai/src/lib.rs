//! AI orchestration module for RELIQ.

mod error;
mod service;

pub use error::AiError;
pub use service::AiService;

/// Creates a new AI service instance.
pub fn create_service() -> AiService {
    AiService::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_ai_service() {
        let service = create_service();
        assert_eq!(service.status(), "ready");
    }
}
