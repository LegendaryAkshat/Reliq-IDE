//! Workspace management module for RELIQ.

mod error;
mod service;

pub use error::WorkspaceError;
pub use service::WorkspaceService;

/// Creates a new workspace service instance.
pub fn create_service() -> WorkspaceService {
    WorkspaceService::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_workspace_service() {
        let service = create_service();
        assert_eq!(service.status(), "ready");
    }
}
