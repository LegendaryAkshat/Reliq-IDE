/// Jobs service facade for background task orchestration.
#[derive(Debug, Clone)]
pub struct JobsService {
    status: String,
}

impl JobsService {
    pub fn new() -> Self {
        Self {
            status: String::from("ready"),
        }
    }

    pub fn status(&self) -> &str {
        &self.status
    }
}

impl Default for JobsService {
    fn default() -> Self {
        Self::new()
    }
}
