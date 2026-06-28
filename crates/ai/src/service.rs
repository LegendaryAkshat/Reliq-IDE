/// AI service facade for future orchestration capabilities.
#[derive(Debug, Clone)]
pub struct AiService {
    status: String,
}

impl AiService {
    pub fn new() -> Self {
        Self {
            status: String::from("ready"),
        }
    }

    pub fn status(&self) -> &str {
        &self.status
    }
}

impl Default for AiService {
    fn default() -> Self {
        Self::new()
    }
}
