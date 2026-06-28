//! Dependency graph module for RELIQ.

mod error;
mod service;

pub use error::GraphError;
pub use service::GraphService;

/// Creates a new graph service instance.
pub fn create_service() -> GraphService {
    GraphService::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_graph_service() {
        let service = create_service();
        assert_eq!(service.status(), "ready");
    }
}
