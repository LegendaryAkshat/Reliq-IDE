//! Application updater module for RELIQ.

mod error;
mod service;

pub use error::UpdaterError;
pub use service::UpdaterService;

/// Creates a new updater service instance.
pub fn create_service() -> UpdaterService {
    UpdaterService::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_updater_service() {
        let service = create_service();
        assert_eq!(service.status(), "ready");
    }
}
