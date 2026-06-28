/// Authentication service facade.
#[derive(Debug, Clone)]
pub struct AuthService {
    status: String,
}

impl AuthService {
    pub fn new() -> Self {
        Self {
            status: String::from("ready"),
        }
    }

    pub fn status(&self) -> &str {
        &self.status
    }
}

impl Default for AuthService {
    fn default() -> Self {
        Self::new()
    }
}
