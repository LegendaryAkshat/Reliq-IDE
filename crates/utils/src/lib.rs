//! Shared utility functions for RELIQ.

mod error;
mod identifiers;

pub use error::UtilsError;
pub use identifiers::generate_identifier;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_unique_identifiers() {
        let first = generate_identifier("session");
        let second = generate_identifier("session");
        assert_ne!(first, second);
        assert!(first.starts_with("session-"));
    }
}
