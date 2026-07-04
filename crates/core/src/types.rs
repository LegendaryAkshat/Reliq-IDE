use crate::CoreError;
use serde::{Deserialize, Serialize};

/// Standard result type for RELIQ crates.
pub type ReliqResult<T> = Result<T, CoreError>;

/// Semantic version representation for the RELIQ platform.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlatformVersion {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
    pub label: String,
}

impl PlatformVersion {
    pub fn to_display_string(&self) -> String {
        format!(
            "{}.{}.{}-{}",
            self.major, self.minor, self.patch, self.label
        )
    }
}
