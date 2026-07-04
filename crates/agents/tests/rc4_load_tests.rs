//! RC-4 Phase: Concurrency & Load Tests

use serde_json::json;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use reliq_agents::config::RuntimeConfig;
use reliq_agents::context::ExecutionContext;
use reliq_agents::executor::StageExecutor;
use reliq_agents::registry::AgentRegistry;
use reliq_agents::runtime::{ExecutionRuntime, ExecutionState};
use reliq_core::artifacts::{ArtifactId, ImmutableArtifact};
use reliq_memory::traits::MemoryFacade;
use reliq_planner::graph::{DependencyGraph, NodeId};
use reliq_planner::plan::ExecutionPlan;
use reliq_planner::task::{AgentCapability, ExecutionTask, ExecutionTaskMode, PlannedTask};

struct MockLlmProvider {
    call_count: AtomicUsize,
    delay_ms: u64,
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
        if self.delay_ms > 0 {
            tokio::time::sleep(Duration::from_millis(self.delay_ms)).await;
        }
        Ok(reliq_ai::provider::CompletionResponse {
            content: "{\"summary\": \"test\", \"purpose\": \"test\", \"inputs\": [], \"outputs\": [], \"dependencies\": [], \"business_processes\": [], \"rules\": [], \"assumptions\": [], \"confidence\": 100, \"evidence\": []}".to_string(),
            usage: reliq_ai::provider::TokenUsage::default(),
            model: "mock-model".to_string(),
            finish_reason: Some("stop".to_string()),
            request_id: None,
            latency_ms: self.delay_ms,
        })
    }

    async fn structured(
        &self,
        request: reliq_ai::provider::CompletionRequest,
    ) -> Result<reliq_ai::provider::CompletionResponse, reliq_ai::error::AiError> {
        self.chat(request).await
    }
}

struct MockMemoryFacade {
    artifacts: std::sync::RwLock<HashMap<ArtifactId, ImmutableArtifact>>,
}

impl MockMemoryFacade {
    fn new() -> Self {
        Self {
            artifacts: std::sync::RwLock::new(HashMap::new()),
        }
    }
}

impl MemoryFacade for MockMemoryFacade {
    fn load_artifact(&self, id: &ArtifactId) -> reliq_memory::traits::Result<ImmutableArtifact> {
        self.artifacts
            .read()
            .unwrap()
            .get(id)
            .cloned()
            .ok_or_else(|| reliq_memory::traits::MemoryError::NotFound(id.to_string()))
    }
}

fn build_test_plan(node_count: usize) -> ExecutionPlan {
    let mut graph = DependencyGraph::new();
    let mut tasks = std::collections::BTreeMap::new();

    // Create a chain of nodes: 0 -> 1 -> 2 ...
    for i in 0..node_count {
        let n = NodeId::from(i.to_string().as_str());
        graph.nodes.insert(n.clone());
        if i > 0 {
            let prev = NodeId::from((i - 1).to_string().as_str());
            graph.edges.push((prev, n.clone()));
        }

        tasks.insert(
            n.clone(),
            PlannedTask {
                task_id: n.clone(),
                task: ExecutionTask {
                    name: format!("Task {i}"),
                    description: None,
                },
                capability: AgentCapability::Explain,
                mode: ExecutionTaskMode::Execute,
                fingerprint: None,
            },
        );
    }

    let schedule = graph.topological_sort().unwrap();
    ExecutionPlan::new(graph, schedule, tasks)
}

async fn run_concurrent_load_test(num_plans: usize, nodes_per_plan: usize, delay_ms: u64) {
    let mut registry = AgentRegistry::new();
    registry.register_builtin_specialists();

    let registry = Arc::new(registry);

    let provider = Arc::new(MockLlmProvider {
        call_count: AtomicUsize::new(0),
        delay_ms,
    });

    let memory = Arc::new(MockMemoryFacade::new());

    let mut handles = vec![];

    for _ in 0..num_plans {
        let plan = build_test_plan(nodes_per_plan);
        let exec_clone = StageExecutor::new(registry.clone(), provider.clone());
        let mem_clone = memory.clone();

        let handle = tokio::spawn(async move {
            let runtime = ExecutionRuntime::new(RuntimeConfig::default(), exec_clone)
                .with_memory_facade(mem_clone);
            let context = ExecutionContext::new(plan);
            let input = json!({ "code": "IDENTIFICATION DIVISION.\nPROGRAM-ID. HELLO." });

            let res = runtime.execute(context, &input).await;
            assert_eq!(res.state, ExecutionState::Completed);
            res.metrics.execution.stages_executed
        });
        handles.push(handle);
    }

    let mut total_executed = 0;
    for handle in handles {
        let executed = handle.await.expect("task panicked");
        total_executed += executed;
    }

    assert_eq!(
        total_executed,
        num_plans * nodes_per_plan,
        "Mismatch in total stages executed"
    );
    assert_eq!(
        provider.call_count.load(Ordering::SeqCst),
        num_plans * nodes_per_plan,
        "Mismatch in total LLM calls"
    );
}

#[tokio::test]
async fn test_rc4_concurrency_10_plans() {
    run_concurrent_load_test(10, 3, 5).await;
}

#[tokio::test]
async fn test_rc4_concurrency_50_plans() {
    run_concurrent_load_test(50, 3, 2).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn test_rc4_concurrency_250_plans() {
    run_concurrent_load_test(250, 2, 1).await;
}
