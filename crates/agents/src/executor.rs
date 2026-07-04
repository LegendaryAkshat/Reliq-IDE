use crate::context::ExecutionContext;
use crate::registry::AgentRegistry;
use reliq_planner::graph::NodeId;
use reliq_planner::task::AgentCapability;
use serde_json::Value;
use std::sync::Arc;

/// Responsible for executing a single stage.
pub struct StageExecutor {
    registry: Arc<AgentRegistry>,
    provider: Arc<dyn reliq_ai::provider::LlmProvider>,
}

impl StageExecutor {
    pub fn new(
        registry: Arc<AgentRegistry>,
        provider: Arc<dyn reliq_ai::provider::LlmProvider>,
    ) -> Self {
        Self { registry, provider }
    }

    /// Executes a single stage (node) using the resolved agent.
    pub async fn execute(
        &self,
        node_id: &NodeId,
        context: &mut ExecutionContext,
        capability: &AgentCapability,
        input: &Value,
    ) -> Result<(), anyhow::Error> {
        let agents = self.registry.resolve(capability);
        if agents.is_empty() {
            return Err(anyhow::anyhow!(
                "No agent found for capability: {:?}",
                capability
            ));
        }

        let target_agent = &agents[0];

        // Execute the agent
        let result = target_agent.execute(input, self.provider.as_ref()).await?;

        // Collect artifacts securely as auditable ImmutableArtifacts (ADR-0040)
        for (key, artifact) in result.artifacts {
            let scoped_key = format!("{}:{}", node_id.0, key);

            // Resolve parent artifacts from upstream dependencies in the execution graph (ADR-0039)
            let mut parent_artifacts = Vec::new();
            for edge in &context.plan.graph.edges {
                if &edge.1 == node_id {
                    let parent_node = &edge.0;
                    let prefix = format!("{}:", parent_node.0);
                    parent_artifacts.extend(context.artifacts.get_keys_with_prefix(&prefix));
                }
            }

            // Compute content hash
            use sha2::{Digest, Sha256};
            let content_bytes = serde_json::to_vec(&artifact).unwrap_or_default();
            let mut hasher = Sha256::new();
            hasher.update(&content_bytes);
            let content_hash = hex::encode(hasher.finalize());

            let agent_manifest = target_agent.manifest();

            let execution_fingerprint = context
                .plan
                .tasks
                .get(node_id)
                .and_then(|t| t.fingerprint.as_ref())
                .map(reliq_core::versions::CanonicalFingerprint::fingerprint_id);

            let manifest = crate::manifest::ArtifactManifest {
                artifact_id: crate::manifest::ArtifactId::new(),
                artifact_type: key,
                schema_version: agent_manifest.schema_version,
                producer_agent: agent_manifest.id,
                producer_version: agent_manifest.version,
                execution_id: context.manifest.execution_id,
                created_at: chrono::Utc::now(),
                content_hash,
                parent_artifacts,
                execution_fingerprint,
            };

            let immutable_artifact = crate::manifest::ImmutableArtifact {
                manifest,
                content: artifact,
            };

            context.artifacts.store(scoped_key, immutable_artifact);
        }

        // Incorporate diagnostics if necessary (handled by the caller or runtime)
        if let Some(trace) = result.trace {
            context.manifest.add_trace(trace);
        }

        Ok(())
    }
}
