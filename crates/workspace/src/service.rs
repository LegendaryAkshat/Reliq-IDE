/// Workspace service facade for project management.
#[derive(Debug, Clone)]
pub struct WorkspaceService {
    status: String,
}

impl WorkspaceService {
    pub fn new() -> Self {
        Self {
            status: String::from("ready"),
        }
    }

    pub fn status(&self) -> &str {
        &self.status
    }
}

impl Default for WorkspaceService {
    fn default() -> Self {
        Self::new()
    }
}
