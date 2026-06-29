//! Dataset management module for RELIQ.

mod error;
mod service;
mod routes;

pub use error::DatasetsError;
pub use service::DatasetsService;
pub use routes::handle_datasets_route;

/// Creates a new datasets service instance.
pub fn create_service() -> DatasetsService {
    DatasetsService::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_datasets_service() {
        let service = create_service();
        assert_eq!(service.status(), "ready");
    }
}
