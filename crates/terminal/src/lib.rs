//! Terminal automation module for RELIQ.

mod error;
mod service;

pub use error::TerminalError;
pub use service::TerminalService;

/// Creates a new terminal service instance.
pub fn create_service() -> TerminalService {
    TerminalService::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_terminal_service() {
        let service = create_service();
        assert_eq!(service.status(), "ready");
    }
}
