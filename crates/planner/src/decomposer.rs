use crate::hash::CanonicalSerialize;

/// Component version wrapper.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ComponentVersion(pub String);

/// Decomposer identifier wrapper.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DecomposerId(pub String);

/// Synchronous trait for planning components.
/// Planning is deterministic and CPU-bound.
pub trait ObjectiveDecomposer: Send + Sync + std::fmt::Debug {
    /// The unique identifier of this decomposer.
    fn id(&self) -> DecomposerId;
    /// The version of this component.
    fn version(&self) -> ComponentVersion;

    /// Perform decomposition synchronously.
    ///
    /// **Invariant**: Decomposers may create root tasks; planning rules may only refine them.
    /// # Errors
    /// Returns an error if decomposition fails.
    fn decompose(&self) -> Result<(), anyhow::Error>;

    /// Must be able to canonically serialize for hashing.
    fn canonical_bytes(&self) -> Vec<u8>;
}

impl CanonicalSerialize for dyn ObjectiveDecomposer {
    fn canonical_bytes(&self) -> Vec<u8> {
        self.canonical_bytes()
    }
}
