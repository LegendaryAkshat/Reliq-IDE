//! Agents Crate
//!
//! # Architecture Decision Records (ADRs)
//! - **ADR-0025**: Execution never mutates planning artifacts.
//! - **ADR-0026**: Prompt building is strictly isolated from runtime and planning.
//! - **ADR-0027**: All specialist agents are registered through the `AgentRegistry`.
//! - **ADR-0028**: Only the `ai` crate is authorized to interface with LLMs.
//! - **ADR-0029**: Cooperative Cancellation - Execution may only terminate at deterministic checkpoints.
//! - **ADR-0030**: Execution Events - All runtime progress is represented as immutable append-only events.
//! - **ADR-0031**: Stage Executor Isolation - `StageExecutor` is responsible only for executing a single scheduled stage.
//! - **ADR-0032**: Execution Result Contract - `ExecutionResult` is the exclusive immutable output of the runtime.
//! - **ADR-0033**: Specialist Agent Isolation - Each specialist agent is responsible for a single analytical capability and does not invoke other agents directly.
//! - **ADR-0034**: Structured Agent Output - Every agent must emit a versioned, schema-validated structured result. Free-form text is never the platform contract.
//! - **ADR-0035**: Prompt Versioning - Every prompt template is versioned, and the version used for execution is recorded in the execution manifest.
//! - **ADR-0036**: Context Construction Isolation - Context construction is deterministic and independent of prompt rendering or provider-specific behavior.
//! - **ADR-0037**: Agent Statelessness - Specialist agents must be pure, stateless functions of their input. All execution state shall reside in ExecutionContext, ArtifactStore, or immutable execution artifacts.
//! - **ADR-0038**: Agent SDK Stability - The `sdk` module is the only public API surface for agent development. Everything outside `reliq-agents` is considered an SDK consumer. Enterprise plugins, internal plugins, future specialists, community extensions, and testing harnesses must depend only on `sdk` re-exports and never on internal modules.
//! - **ADR-0039**: Synthesis Agents Consume Artifacts, Not Agents - Synthesis agents may consume only immutable execution artifacts produced by upstream execution stages. They may never invoke, reference, or depend on concrete specialist implementations directly.
//! - **ADR-0040**: Artifact Immutability - Once an artifact has been produced by an execution stage it is immutable. Specialist agents cannot modify existing artifacts; they may only create new artifacts. All produced artifacts must capture structured audit metadata in an `ArtifactManifest`.

#![allow(unused_assignments)]
pub mod agent;
pub mod cache;
pub mod capability_matrix;
pub mod config;
pub mod context;
pub mod coordinator;
pub mod events;
pub mod executor;
pub mod manifest;
pub mod metrics;
pub mod policies;
pub mod registry;
pub mod reuse_metrics;
pub mod runtime;
pub mod sdk;
pub mod specialists;

#[cfg(test)]
mod tests {
    use crate::agent::{Agent, AgentDiagnostics, AgentResult, ScientificObservation};
    use crate::config::RuntimeConfig;
    use crate::context::ExecutionContext;
    use crate::executor::StageExecutor;
    use crate::registry::AgentRegistry;
    use crate::runtime::{ExecutionRuntime, ExecutionState};
    use reliq_ai::provider::{CompletionRequest, LlmProvider};
    use reliq_planner::graph::{DependencyGraph, NodeId};
    use reliq_planner::plan::ExecutionPlan;
    use reliq_planner::task::AgentCapability;
    use serde_json::json;
    use std::sync::Arc;

    struct DummyAgent;

    #[async_trait::async_trait]
    impl Agent for DummyAgent {
        fn manifest(&self) -> crate::agent::AgentManifest {
            crate::agent::AgentManifest {
                id: "dummy_agent".to_string(),
                version: "1.0.0".to_string(),
                capability: AgentCapability::Explain,
                prompt_version: "1.0.0".to_string(),
                schema_version: "1.0.0".to_string(),
            }
        }

        async fn execute(
            &self,
            _input: &serde_json::Value,
            provider: &dyn LlmProvider,
        ) -> Result<AgentResult, anyhow::Error> {
            let req = CompletionRequest {
                messages: vec![],
                schema: None,
                model: "dummy".to_string(),
                temperature: 0.0,
            };
            let resp = provider.chat(req).await?;

            let mut artifacts = std::collections::HashMap::new();
            artifacts.insert("dummy_art".to_string(), json!({"data": resp.content}));

            Ok(AgentResult {
                artifacts,
                observations: vec![ScientificObservation {
                    inference: "Test".to_string(),
                    evidence: vec![],
                    conclusion: "Done".to_string(),
                }],
                structured_output: None,
                diagnostics: AgentDiagnostics::default(),
                trace: None,
            })
        }
    }

    #[tokio::test]
    async fn test_execution_runtime_with_mock_provider() {
        let mut registry = AgentRegistry::new();
        registry.register(Arc::new(DummyAgent));
        let registry = Arc::new(registry);

        let provider = Arc::new(reliq_ai::mock::MockProvider);

        let executor = StageExecutor::new(registry.clone(), provider.clone());
        let config = RuntimeConfig::default();
        let runtime = ExecutionRuntime::new(config, executor);

        let mut graph = DependencyGraph::new();
        graph.nodes.insert(NodeId::from("Task1"));
        let schedule = vec![NodeId::from("Task1")];
        use reliq_planner::task::{ExecutionTask, ExecutionTaskMode, PlannedTask};
        use std::collections::BTreeMap;
        let mut tasks = BTreeMap::new();
        tasks.insert(
            NodeId("Task1".to_string()),
            PlannedTask {
                task_id: NodeId::from("dummy"),
                task: ExecutionTask {
                    name: "dummy".into(),
                    description: None,
                },
                capability: AgentCapability::Explain,
                mode: ExecutionTaskMode::Execute,
                fingerprint: None,
            },
        );
        let plan = ExecutionPlan::new(graph, schedule, tasks);

        let context = ExecutionContext::new(plan);
        let input = json!({});

        let result = runtime.execute(context, &input).await;

        assert_eq!(result.state, ExecutionState::Completed);
        let art = result.artifacts.get_content("Task1:dummy_art").unwrap();
        assert_eq!(art["data"], "Mock response");
    }

    #[tokio::test]
    async fn test_execution_cancellation_before_execution() {
        let mut registry = AgentRegistry::new();
        registry.register(Arc::new(DummyAgent));
        let registry = Arc::new(registry);
        let provider = Arc::new(reliq_ai::mock::MockProvider);

        let executor = StageExecutor::new(registry.clone(), provider.clone());
        let runtime = ExecutionRuntime::new(RuntimeConfig::default(), executor);

        use std::collections::BTreeMap;
        let context = ExecutionContext::new(ExecutionPlan::new(
            DependencyGraph::new(),
            vec![],
            BTreeMap::new(),
        ));
        // Cancel token immediately
        context.cancellation_token.cancel();

        let result = runtime.execute(context, &json!({})).await;

        assert_eq!(result.state, ExecutionState::Cancelled);
    }
}
