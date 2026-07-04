use crate::decomposer::{ComponentVersion, DecomposerId, ObjectiveDecomposer};
use crate::hash::PlanHash;
use crate::registry::FrozenRegistry;
use std::sync::Arc;

/// Pre-computed metadata representing a frozen decomposer in the pipeline.
pub struct FrozenDecomposer {
    /// The decomposer's unique ID.
    pub id: DecomposerId,
    /// The decomposer's version.
    pub version: ComponentVersion,
    /// The pre-computed canonical hash of the decomposer implementation.
    pub implementation_hash: PlanHash,
    /// The actual decomposer reference.
    pub decomposer: Arc<dyn ObjectiveDecomposer>,
}

/// The deterministic execution pipeline for planning tasks.
///
/// **Invariant**: The `PlanningPipeline` execution order is purely deterministic based on the
/// provided `FrozenRegistry` and explicitly ignores runtime insertion order.
///
/// **Lifecycle**: The pipeline takes ownership of (or reference to) the frozen registry at construction,
/// pre-computes all hashes, and caches the ordered list for execution.
pub struct PlanningPipeline {
    active_decomposers: Vec<FrozenDecomposer>,
}

impl PlanningPipeline {
    /// Creates a new pipeline from a frozen registry.
    #[must_use]
    #[allow(clippy::needless_pass_by_value)]
    pub fn new(registry: FrozenRegistry) -> Self {
        let mut active_decomposers = Vec::new();

        for decomposer in registry.iter() {
            let hash = PlanHash::compute(decomposer.as_ref());
            active_decomposers.push(FrozenDecomposer {
                id: decomposer.id(),
                version: decomposer.version(),
                implementation_hash: hash,
                decomposer,
            });
        }

        Self { active_decomposers }
    }

    /// Returns the deterministic, ordered list of active decomposers.
    #[must_use]
    pub fn active_decomposers(&self) -> &[FrozenDecomposer] {
        &self.active_decomposers
    }
}
