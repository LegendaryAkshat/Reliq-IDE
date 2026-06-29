//! Job orchestration module for RELIQ.

mod error;
mod service;
mod routes;

pub use error::JobsError;
pub use service::JobsService;
pub use routes::handle_jobs_route;

/// Creates a new jobs service instance.
pub fn create_service() -> JobsService {
    JobsService::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_jobs_service() {
        let service = create_service();
        assert_eq!(service.status(), "ready");
    }
}
