/// Graph service facade for dependency analysis.
#[derive(Debug, Clone)]
pub struct GraphService {
    status: String,
}

impl GraphService {
    pub fn new() -> Self {
        Self {
            status: String::from("ready"),
        }
    }

    pub fn status(&self) -> &str {
        &self.status
    }
}

impl Default for GraphService {
    fn default() -> Self {
        Self::new()
    }
}
