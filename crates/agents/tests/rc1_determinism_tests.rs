//! RC-1 Phase: Replay Determinism Tests

use serde_json::json;
use sha2::{Digest, Sha256};
use std::sync::Arc;

use reliq_agents::config::RuntimeConfig;
use reliq_agents::context::ExecutionContext;
use reliq_agents::executor::StageExecutor;
use reliq_agents::registry::AgentRegistry;
use reliq_agents::runtime::{ExecutionResult, ExecutionRuntime, ExecutionState};
use reliq_core::artifacts::{CanonicalSerializer, PlanHash};
use reliq_planner::graph::{DependencyGraph, NodeId};
use reliq_planner::plan::{ExecutionPlan, PlanCanonicalSerializer};
use reliq_planner::task::{AgentCapability, ExecutionTask, ExecutionTaskMode, PlannedTask};

struct DeterministicReplayProvider;

#[async_trait::async_trait]
impl reliq_ai::provider::LlmProvider for DeterministicReplayProvider {
    fn capabilities(&self) -> reliq_ai::provider::ProviderCapabilities {
        reliq_ai::provider::ProviderCapabilities::default()
    }

    async fn chat(
        &self,
        _request: reliq_ai::provider::CompletionRequest,
    ) -> Result<reliq_ai::provider::CompletionResponse, reliq_ai::error::AiError> {
        Ok(reliq_ai::provider::CompletionResponse {
            content: "{\"summary\": \"test\", \"purpose\": \"test\", \"inputs\": [], \"outputs\": [], \"dependencies\": [], \"business_processes\": [], \"rules\": [], \"assumptions\": [], \"confidence\": 100, \"evidence\": []}".to_string(),
            usage: reliq_ai::provider::TokenUsage::default(),
            model: "deterministic-model".to_string(),
            finish_reason: Some("stop".to_string()),
            request_id: None,
            latency_ms: 10,
        })
    }

    async fn structured(
        &self,
        _request: reliq_ai::provider::CompletionRequest,
    ) -> Result<reliq_ai::provider::CompletionResponse, reliq_ai::error::AiError> {
        Ok(reliq_ai::provider::CompletionResponse {
            content: "{\"summary\": \"test\", \"purpose\": \"test\", \"inputs\": [], \"outputs\": [], \"dependencies\": [], \"business_processes\": [], \"rules\": [], \"assumptions\": [], \"confidence\": 100, \"evidence\": []}".to_string(),
            usage: reliq_ai::provider::TokenUsage::default(),
            model: "deterministic-model".to_string(),
            finish_reason: Some("stop".to_string()),
            request_id: None,
            latency_ms: 10,
        })
    }
}

async fn build_and_run_pipeline() -> (ExecutionPlan, ExecutionResult) {
    let mut graph = DependencyGraph::new();
    let n1 = NodeId::from("1");
    let n2 = NodeId::from("2");

    graph.nodes.insert(n1.clone());
    graph.nodes.insert(n2.clone());
    graph.edges.push((n1.clone(), n2.clone()));

    let schedule = graph.topological_sort().unwrap();

    let mut tasks = std::collections::BTreeMap::new();
    tasks.insert(
        n1.clone(),
        PlannedTask {
            task_id: n1.clone(),
            task: ExecutionTask {
                name: "Explain COBOL".into(),
                description: None,
            },
            capability: AgentCapability::Explain,
            mode: ExecutionTaskMode::Execute,
            fingerprint: None,
        },
    );
    tasks.insert(
        n2.clone(),
        PlannedTask {
            task_id: n2.clone(),
            task: ExecutionTask {
                name: "Extract Rules".into(),
                description: None,
            },
            capability: AgentCapability::BusinessRuleExtraction,
            mode: ExecutionTaskMode::Execute,
            fingerprint: None,
        },
    );

    let plan = ExecutionPlan::new(graph, schedule, tasks);
    let context = ExecutionContext::new(plan.clone());

    let input = json!({
        "code": "IDENTIFICATION DIVISION.\nPROGRAM-ID. HELLO.",
        "explain_output": {"summary": "test"}
    });

    let mut registry = AgentRegistry::new();
    registry.register_builtin_specialists();

    let provider = Arc::new(DeterministicReplayProvider);
    let executor = StageExecutor::new(Arc::new(registry), provider);
    let runtime = ExecutionRuntime::new(RuntimeConfig::default(), executor);

    let res = runtime.execute(context, &input).await;
    (plan, res)
}

fn hash_bytes(data: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let mut result = [0u8; 32];
    result.copy_from_slice(&hasher.finalize());
    result
}

#[tokio::test]
async fn test_rc1_replay_determinism() {
    let (plan1, mut res1) = build_and_run_pipeline().await;
    let (plan2, mut res2) = build_and_run_pipeline().await;

    assert_eq!(res1.state, ExecutionState::Completed);
    assert_eq!(res2.state, ExecutionState::Completed);

    // 1. ExecutionPlan determinism
    let serializer = PlanCanonicalSerializer;
    let plan1_bytes = serializer.canonical_bytes(&plan1);
    let plan2_bytes = serializer.canonical_bytes(&plan2);
    assert_eq!(
        plan1_bytes, plan2_bytes,
        "ExecutionPlan bytes must be identical"
    );
    assert_eq!(
        hash_bytes(&plan1_bytes),
        hash_bytes(&plan2_bytes),
        "ExecutionPlan SHA-256 must be identical"
    );

    // ExecutionPlan hashes directly
    let ph1 = PlanHash::compute_with(&plan1, &serializer);
    let ph2 = PlanHash::compute_with(&plan2, &serializer);
    assert_eq!(ph1, ph2, "PlanHashes must be identical");

    // Normalize execution_id so manifests can be compared directly
    res1.manifest.execution_id = reliq_core::artifacts::ExecutionId::nil();
    res2.manifest.execution_id = reliq_core::artifacts::ExecutionId::nil();
    // Normalize total execution time for determinism
    res1.manifest.total_execution_time_ms = 0;
    res2.manifest.total_execution_time_ms = 0;

    // 2. ExecutionManifest determinism
    let m1_bytes = serde_json::to_vec(&res1.manifest).unwrap();
    let m2_bytes = serde_json::to_vec(&res2.manifest).unwrap();
    assert_eq!(
        m1_bytes, m2_bytes,
        "ExecutionManifest bytes must be identical"
    );
    assert_eq!(
        hash_bytes(&m1_bytes),
        hash_bytes(&m2_bytes),
        "ExecutionManifest SHA-256 must be identical"
    );

    // 3. ExecutionTrace determinism
    // For trace we normalize latency
    for t in &mut res1.manifest.traces {
        t.latency_ms = 0;
    }
    for t in &mut res2.manifest.traces {
        t.latency_ms = 0;
    }
    let t1_bytes = serde_json::to_vec(&res1.manifest.traces).unwrap();
    let t2_bytes = serde_json::to_vec(&res2.manifest.traces).unwrap();
    assert_eq!(t1_bytes, t2_bytes, "ExecutionTrace bytes must be identical");

    // 5. ArtifactStore / ImmutableArtifact determinism
    assert_eq!(
        res1.artifacts.len(),
        res2.artifacts.len(),
        "Artifact counts must be identical"
    );
    for (node_id, mut art1) in res1.artifacts.iter().map(|(k, v)| (k.clone(), v.clone())) {
        let mut art2 = res2
            .artifacts
            .get(&node_id)
            .expect("Artifact must exist in Run B")
            .clone();

        // Normalize time and IDs in artifacts
        art1.manifest.execution_id = reliq_core::artifacts::ExecutionId::nil();
        art2.manifest.execution_id = reliq_core::artifacts::ExecutionId::nil();
        art1.manifest.artifact_id = reliq_core::artifacts::ArtifactId::nil();
        art2.manifest.artifact_id = reliq_core::artifacts::ArtifactId::nil();
        let epoch = chrono::DateTime::from_timestamp(0, 0).unwrap();
        art1.manifest.created_at = epoch;
        art2.manifest.created_at = epoch;

        // Ensure execution_fingerprint determinism is verified
        assert_eq!(
            art1.manifest.execution_fingerprint, art2.manifest.execution_fingerprint,
            "ExecutionFingerprint must be identical"
        );

        // Assert ImmutableArtifact byte-for-byte equality
        let a1_bytes = serde_json::to_vec(&art1).unwrap();
        let a2_bytes = serde_json::to_vec(&art2).unwrap();
        assert_eq!(
            a1_bytes, a2_bytes,
            "ImmutableArtifact for node {} must be byte-for-byte identical",
            node_id
        );

        // Artifact manifests specifically
        let am1_bytes = serde_json::to_vec(&art1.manifest).unwrap();
        let am2_bytes = serde_json::to_vec(&art2.manifest).unwrap();
        assert_eq!(
            am1_bytes, am2_bytes,
            "ArtifactManifest for node {} must be identical",
            node_id
        );
    }
}
