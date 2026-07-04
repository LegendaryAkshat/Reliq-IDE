//! End-to-end reuse integration test.
//!
//! Executes one node normally and reuses another via the memory facade,
//! asserting the reused node yields the cached artifact without re-execution
//! and that reuse/execution metrics are reported correctly.

use std::collections::BTreeMap;
use std::sync::Arc;

use serde_json::json;

use reliq_agents::agent::{
    Agent, AgentDiagnostics, AgentManifest, AgentResult, ScientificObservation,
};
use reliq_agents::config::RuntimeConfig;
use reliq_agents::context::ExecutionContext;
use reliq_agents::executor::StageExecutor;
use reliq_agents::registry::AgentRegistry;
use reliq_agents::runtime::{ExecutionRuntime, ExecutionState};

use reliq_core::artifacts::{ArtifactId, ArtifactManifest, ExecutionId, ImmutableArtifact};
use reliq_memory::{MemoryFacade, MemoryService, RunRecord};

use reliq_planner::graph::{DependencyGraph, NodeId};
use reliq_planner::plan::ExecutionPlan;
use reliq_planner::task::{AgentCapability, ExecutionTask, ExecutionTaskMode, PlannedTask};

struct DummyAgent;

#[async_trait::async_trait]
impl Agent for DummyAgent {
    fn manifest(&self) -> AgentManifest {
        AgentManifest {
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
        provider: &dyn reliq_ai::provider::LlmProvider,
    ) -> Result<AgentResult, anyhow::Error> {
        let req = reliq_ai::provider::CompletionRequest {
            messages: vec![],
            schema: None,
            model: "dummy".to_string(),
            temperature: 0.0,
        };
        let resp = provider.chat(req).await?;
        let mut artifacts = std::collections::HashMap::new();
        artifacts.insert("dummy_art".to_string(), json!({ "data": resp.content }));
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

fn planned(node: &str, capability: AgentCapability, mode: ExecutionTaskMode) -> PlannedTask {
    PlannedTask {
        task_id: NodeId::from(node),
        task: ExecutionTask {
            name: node.to_string(),
            description: None,
        },
        capability,
        mode,
        fingerprint: None,
    }
}

#[tokio::test]
async fn executes_some_nodes_and_reuses_others() {
    // --- Seed the memory layer with a cached artifact --------------------
    let memory = MemoryService::in_memory().expect("in-memory memory service");
    let execution_id = ExecutionId::new();
    let cached_id = ArtifactId::new();

    memory
        .store_run(&RunRecord {
            execution_id,
            plan_hash: "deadbeef".into(),
            manifest_json: "{}".into(),
            created_at: chrono::Utc::now().to_rfc3339(),
            execution_fingerprints: vec![],
        })
        .unwrap();

    memory
        .store_artifact(&ImmutableArtifact {
            manifest: ArtifactManifest {
                artifact_id: cached_id,
                artifact_type: "cached_result".into(),
                schema_version: "1.0.0".into(),
                producer_agent: "dummy_agent".into(),
                producer_version: "1.0.0".into(),
                execution_id,
                created_at: chrono::Utc::now(),
                content_hash: "hash".into(),
                parent_artifacts: vec![],
                execution_fingerprint: None,
            },
            content: json!({ "cached": true, "value": 42 }),
        })
        .unwrap();

    let facade: Arc<dyn MemoryFacade> = Arc::new(memory);

    // --- Build a plan: one Execute node, one Reuse node ------------------
    let mut registry = AgentRegistry::new();
    registry.register(Arc::new(DummyAgent));
    let registry = Arc::new(registry);
    let provider = Arc::new(reliq_ai::mock::MockProvider);
    let executor = StageExecutor::new(registry, provider);

    let runtime =
        ExecutionRuntime::new(RuntimeConfig::default(), executor).with_memory_facade(facade);

    let mut graph = DependencyGraph::new();
    graph.nodes.insert(NodeId::from("Exec"));
    graph.nodes.insert(NodeId::from("Reuse"));
    let schedule = vec![NodeId::from("Exec"), NodeId::from("Reuse")];

    let mut tasks = BTreeMap::new();
    tasks.insert(
        NodeId::from("Exec"),
        planned("Exec", AgentCapability::Explain, ExecutionTaskMode::Execute),
    );
    tasks.insert(
        NodeId::from("Reuse"),
        planned(
            "Reuse",
            AgentCapability::Explain,
            ExecutionTaskMode::Reuse {
                artifact_id: cached_id,
            },
        ),
    );

    let plan = ExecutionPlan::new(graph, schedule, tasks);
    let context = ExecutionContext::new(plan);

    let result = runtime.execute(context, &json!({})).await;

    // --- Assertions -------------------------------------------------------
    assert_eq!(result.state, ExecutionState::Completed);

    // The executed node produced a fresh artifact.
    let executed = result
        .artifacts
        .get_content("Exec:dummy_art")
        .expect("executed artifact present");
    assert_eq!(executed["data"], "Mock response");

    // The reused node yielded the cached artifact without re-execution.
    let reused = result
        .artifacts
        .get_content("Reuse:cached_result")
        .expect("reused artifact present");
    assert_eq!(reused["cached"], true);
    assert_eq!(reused["value"], 42);

    // Metrics reflect exactly one execution and one reuse.
    assert_eq!(result.metrics.execution.stages_executed, 1);
    assert_eq!(result.metrics.reuse.cache_hits, 1);
    assert_eq!(result.metrics.reuse.artifacts_loaded, 1);
}
