use crate::manifest::{ExecutionManifest, ImmutableArtifact};
use reliq_planner::plan::ExecutionPlan;
use serde_json::Value;
use std::collections::HashMap;
use tokio_util::sync::CancellationToken;

/// Dedicated storage for agent-generated artifacts.
/// The planner never sees this, and agents write into it.
/// Stored artifacts are guaranteed to be immutable and fully audited.
#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct ArtifactStore {
    artifacts: HashMap<String, ImmutableArtifact>,
}

impl ArtifactStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn store(&mut self, key: String, artifact: ImmutableArtifact) {
        self.artifacts.insert(key, artifact);
    }

    pub fn get(&self, key: &str) -> Option<&ImmutableArtifact> {
        self.artifacts.get(key)
    }

    pub fn get_content(&self, key: &str) -> Option<&Value> {
        self.artifacts.get(key).map(|a| &a.content)
    }

    pub fn get_keys_with_prefix(&self, prefix: &str) -> Vec<String> {
        self.artifacts
            .keys()
            .filter(|k| k.starts_with(prefix))
            .cloned()
            .collect()
    }

    pub fn iter(&self) -> std::collections::hash_map::Iter<'_, String, ImmutableArtifact> {
        self.artifacts.iter()
    }

    pub fn len(&self) -> usize {
        self.artifacts.len()
    }

    pub fn is_empty(&self) -> bool {
        self.artifacts.is_empty()
    }
}

/// Central state object holding the immutable execution plan and all execution state.
#[derive(Debug)]
pub struct ExecutionContext {
    pub plan: ExecutionPlan,
    pub manifest: ExecutionManifest,
    pub artifacts: ArtifactStore,
    pub cancellation_token: CancellationToken,
}

impl ExecutionContext {
    pub fn new(plan: ExecutionPlan) -> Self {
        use reliq_core::artifacts::PlanHash;
        use reliq_planner::plan::PlanCanonicalSerializer;

        let plan_hash = PlanHash::compute_with(&plan, &PlanCanonicalSerializer);

        let mut manifest = ExecutionManifest::new();
        manifest.plan_hash = Some(plan_hash);

        Self {
            plan,
            manifest,
            artifacts: ArtifactStore::new(),
            cancellation_token: CancellationToken::new(),
        }
    }
}
