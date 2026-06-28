/// Datasets service facade.
#[derive(Debug, Clone)]
pub struct DatasetsService {
    status: String,
}

impl DatasetsService {
    pub fn new() -> Self {
        Self {
            status: String::from("ready"),
        }
    }

    pub fn status(&self) -> &str {
        &self.status
    }
}

impl Default for DatasetsService {
    fn default() -> Self {
        Self::new()
    }
}
