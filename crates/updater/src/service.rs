/// Updater service facade for application updates.
#[derive(Debug, Clone)]
pub struct UpdaterService {
    status: String,
}

impl UpdaterService {
    pub fn new() -> Self {
        Self {
            status: String::from("ready"),
        }
    }

    pub fn status(&self) -> &str {
        &self.status
    }
}

impl Default for UpdaterService {
    fn default() -> Self {
        Self::new()
    }
}
