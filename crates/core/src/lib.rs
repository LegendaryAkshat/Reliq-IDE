//! Core domain types and traits for the RELIQ platform.

pub mod artifacts;
mod error;
mod types;
pub mod versions;

pub use error::CoreError;
pub use types::{PlatformVersion, ReliqResult};

/// Returns the current RELIQ platform version.
pub fn platform_version() -> PlatformVersion {
    PlatformVersion {
        major: 0,
        minor: 1,
        patch: 0,
        label: String::from("phase-0"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn platform_version_is_valid() {
        let version = platform_version();
        assert_eq!(version.major, 0);
        assert_eq!(version.minor, 1);
    }
}
