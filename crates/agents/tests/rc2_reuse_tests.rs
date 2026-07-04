//! RC-2 Phase: Memory Reuse Tests

use serde_json::json;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use reliq_agents::config::RuntimeConfig;
use reliq_agents::context::ExecutionContext;
use reliq_agents::executor::StageExecutor;
use reliq_agents::registry::AgentRegistry;
use reliq_agents::runtime::{ExecutionRuntime, ExecutionState};
use reliq_core::artifacts::{ArtifactId, ArtifactManifest, ExecutionId, ImmutableArtifact};
use reliq_memory::traits::MemoryFacade;
use reliq_planner::graph::{DependencyGraph, NodeId};
use reliq_planner::plan::ExecutionPlan;
use reliq_planner::task::{AgentCapability, ExecutionTask, ExecutionTaskMode, PlannedTask};

struct MockLlmProvider {
    call_count: AtomicUsize,
}

#[async_trait::async_trait]
impl reliq_ai::provider::LlmProvider for MockLlmProvider {
    fn capabilities(&self) -> reliq_ai::provider::ProviderCapabilities {
        reliq_ai::provider::ProviderCapabilities::default()
    }

    async fn chat(
        &self,
        _request: reliq_ai::provider::CompletionRequest,
    ) -> Result<reliq_ai::provider::CompletionResponse, reliq_ai::error::AiError> {
        self.call_count.fetch_add(1, Ordering::SeqCst);
        Ok(reliq_ai::provider::CompletionResponse {
            content: "{\"summary\": \"test\", \"purpose\": \"test\", \"inputs\": [], \"outputs\": [], \"dependencies\": [], \"business_processes\": [], \"rules\": [], \"assumptions\": [], \"confidence\": 100, \"evidence\": []}".to_string(),
            usage: reliq_ai::provider::TokenUsage::default(),
            model: "mock-model".to_string(),
            finish_reason: Some("stop".to_string()),
            request_id: None,
            latency_ms: 10,
        })
    }

    async fn structured(
        &self,
        _request: reliq_ai::provider::CompletionRequest,
    ) -> Result<reliq_ai::provider::CompletionResponse, reliq_ai::error::AiError> {
        self.call_count.fetch_add(1, Ordering::SeqCst);
        Ok(reliq_ai::provider::CompletionResponse {
            content: "{\"summary\": \"test\", \"purpose\": \"test\", \"inputs\": [], \"outputs\": [], \"dependencies\": [], \"business_processes\": [], \"rules\": [], \"assumptions\": [], \"confidence\": 100, \"evidence\": []}".to_string(),
            usage: reliq_ai::provider::TokenUsage::default(),
            model: "mock-model".to_string(),
            finish_reason: Some("stop".to_string()),
            request_id: None,
            latency_ms: 10,
        })
    }
}

struct MockMemoryFacade {
    artifacts: HashMap<ArtifactId, ImmutableArtifact>,
}

impl MockMemoryFacade {
    fn new() -> Self {
        Self {
            artifacts: HashMap::new(),
        }
    }

    fn add_artifact(&mut self, artifact: ImmutableArtifact) {
        self.artifacts
            .insert(artifact.manifest.artifact_id, artifact);
    }
}

impl MemoryFacade for MockMemoryFacade {
    fn load_artifact(&self, id: &ArtifactId) -> reliq_memory::traits::Result<ImmutableArtifact> {
        self.artifacts
            .get(id)
            .cloned()
            .ok_or_else(|| reliq_memory::traits::MemoryError::NotFound(id.to_string()))
    }
}

#[tokio::test]
async fn test_rc2_memory_reuse_execution() {
    let mut graph = DependencyGraph::new();
    let n1 = NodeId::from("1");
    let n2 = NodeId::from("2");

    graph.nodes.insert(n1.clone());
    graph.nodes.insert(n2.clone());
    graph.edges.push((n1.clone(), n2.clone()));

    let schedule = graph.topological_sort().unwrap();
    let reused_artifact_id = ArtifactId::new();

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
            mode: ExecutionTaskMode::Reuse {
                artifact_id: reused_artifact_id,
            },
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
    let context = ExecutionContext::new(plan);

    let input = json!({
        "code": "IDENTIFICATION DIVISION.\nPROGRAM-ID. HELLO."
    });

    let mut registry = AgentRegistry::new();
    registry.register_builtin_specialists();

    let provider = Arc::new(MockLlmProvider {
        call_count: AtomicUsize::new(0),
    });

    let executor = StageExecutor::new(Arc::new(registry), provider.clone());

    let mut mock_memory = MockMemoryFacade::new();
    let cached_artifact = ImmutableArtifact {
        manifest: ArtifactManifest {
            artifact_id: reused_artifact_id,
            artifact_type: "explanation".to_string(),
            schema_version: "1.0.0".to_string(),
            producer_agent: "explain_program_agent".to_string(),
            producer_version: "1.0.0".to_string(),
            execution_id: ExecutionId::new(),
            created_at: chrono::Utc::now(),
            content_hash: "dummy_hash".to_string(),
            parent_artifacts: vec![],
            execution_fingerprint: None,
        },
        content: json!({
            "summary": "This is a cached summary",
            "purpose": "This is a cached purpose"
        }),
    };
    mock_memory.add_artifact(cached_artifact);

    let runtime = ExecutionRuntime::new(RuntimeConfig::default(), executor)
        .with_memory_facade(Arc::new(mock_memory));

    let res = runtime.execute(context, &input).await;

    assert_eq!(res.state, ExecutionState::Completed);

    // Node 1 was reused, Node 2 was executed
    assert_eq!(res.metrics.reuse.cache_hits, 1, "Expected 1 cache hit");
    assert_eq!(
        res.metrics.execution.stages_executed, 1,
        "Expected 1 stage executed"
    );

    // Only Node 2 should have triggered the LLM (1 call)
    let llm_calls = provider.call_count.load(Ordering::SeqCst);
    assert_eq!(
        llm_calls, 1,
        "LLM should only be invoked for executed nodes"
    );

    // The ArtifactStore should contain both artifacts
    assert_eq!(
        res.artifacts.len(),
        2,
        "Both artifacts should be in the store"
    );

    // Check that the retrieved artifact matches what we put in memory
    let art1 = res
        .artifacts
        .get("1:explanation")
        .expect("Node 1 artifact should be present");
    assert_eq!(art1.manifest.artifact_id, reused_artifact_id);
    assert_eq!(art1.content["summary"], "This is a cached summary");
}
