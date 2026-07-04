use crate::decomposer::{DecomposerId, ObjectiveDecomposer};
use std::collections::BTreeMap;
use std::sync::Arc;

/// A builder for constructing a `FrozenRegistry`.
///
/// **Lifecycle**: The builder accepts sequential registrations. If a decomposer with an existing ID
/// is registered, it overwrites the previous one. Once `freeze()` is called, the builder is consumed,
/// producing a strictly immutable `FrozenRegistry`.
#[derive(Default)]
pub struct RegistryBuilder {
    decomposers: BTreeMap<DecomposerId, Arc<dyn ObjectiveDecomposer>>,
}

impl RegistryBuilder {
    /// Creates a new empty registry builder.
    #[must_use]
    pub fn new() -> Self {
        Self {
            decomposers: BTreeMap::new(),
        }
    }

    /// Registers a decomposer.
    /// Overwrites any existing decomposer with the same ID.
    #[must_use]
    pub fn register(mut self, decomposer: Arc<dyn ObjectiveDecomposer>) -> Self {
        self.decomposers.insert(decomposer.id(), decomposer);
        self
    }

    /// Consumes the builder and produces an immutable `FrozenRegistry`.
    ///
    /// **Idempotency**: Calling freeze produces the same frozen registry contents.
    #[must_use]
    pub fn freeze(self) -> FrozenRegistry {
        FrozenRegistry {
            decomposers: self.decomposers,
        }
    }
}

/// A strictly immutable registry of active decomposers.
///
/// **Invariant**: Once constructed via `RegistryBuilder::freeze()`, the contents can never be mutated.
/// Iteration over this registry is always lexicographically stable by `DecomposerId`, regardless of insertion order.
pub struct FrozenRegistry {
    decomposers: BTreeMap<DecomposerId, Arc<dyn ObjectiveDecomposer>>,
}

impl FrozenRegistry {
    /// Retrieves a decomposer by ID.
    #[must_use]
    pub fn get(&self, id: &DecomposerId) -> Option<Arc<dyn ObjectiveDecomposer>> {
        self.decomposers.get(id).cloned()
    }

    /// Iterates over all decomposers in lexicographical order by ID.
    pub fn iter(&self) -> impl Iterator<Item = Arc<dyn ObjectiveDecomposer>> + '_ {
        self.decomposers.values().cloned()
    }
}
