/// Terminal service facade for mainframe connectivity.
#[derive(Debug, Clone)]
pub struct TerminalService {
    status: String,
}

impl TerminalService {
    pub fn new() -> Self {
        Self {
            status: String::from("ready"),
        }
    }

    pub fn status(&self) -> &str {
        &self.status
    }
}

impl Default for TerminalService {
    fn default() -> Self {
        Self::new()
    }
}
