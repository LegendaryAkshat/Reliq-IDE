//! RC-3 Phase: Failure Injection and Retry Resilience Tests
#![allow(clippy::field_reassign_with_default)]

use serde_json::json;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use reliq_agents::config::RuntimeConfig;
use reliq_agents::context::ExecutionContext;
use reliq_agents::executor::StageExecutor;
use reliq_agents::registry::AgentRegistry;
use reliq_agents::runtime::{ExecutionRuntime, ExecutionState};
use reliq_ai::error::AiError;
use reliq_planner::graph::{DependencyGraph, NodeId};
use reliq_planner::plan::ExecutionPlan;
use reliq_planner::task::{AgentCapability, ExecutionTask, ExecutionTaskMode, PlannedTask};

struct FailingProvider {
    call_count: AtomicUsize,
    error_type: String,
}

#[async_trait::async_trait]
impl reliq_ai::provider::LlmProvider for FailingProvider {
    fn capabilities(&self) -> reliq_ai::provider::ProviderCapabilities {
        reliq_ai::provider::ProviderCapabilities::default()
    }

    async fn chat(
        &self,
        _request: reliq_ai::provider::CompletionRequest,
    ) -> Result<reliq_ai::provider::CompletionResponse, reliq_ai::error::AiError> {
        self.call_count.fetch_add(1, Ordering::SeqCst);
        if self.error_type == "500" {
            Err(AiError::ServiceUnavailable(
                "HTTP 500 Internal Server Error".into(),
            ))
        } else if self.error_type == "invalid_json" {
            Ok(reliq_ai::provider::CompletionResponse {
                content: "{\"summary\": \"test\", \"broken\": ".to_string(), // Invalid JSON
                usage: reliq_ai::provider::TokenUsage::default(),
                model: "mock-model".to_string(),
                finish_reason: Some("stop".to_string()),
                request_id: None,
                latency_ms: 10,
            })
        } else {
            Err(AiError::ServiceUnavailable("Unknown error".into()))
        }
    }

    async fn structured(
        &self,
        request: reliq_ai::provider::CompletionRequest,
    ) -> Result<reliq_ai::provider::CompletionResponse, reliq_ai::error::AiError> {
        self.chat(request).await
    }
}

async fn build_failing_runtime(
    error_type: &str,
    retries: usize,
) -> (ExecutionRuntime, Arc<FailingProvider>) {
    let mut config = RuntimeConfig::default();
    config.retry_policy = reliq_agents::policies::RetryPolicy::Fixed(retries);

    let mut registry = AgentRegistry::new();
    registry.register_builtin_specialists();

    let provider = Arc::new(FailingProvider {
        call_count: AtomicUsize::new(0),
        error_type: error_type.to_string(),
    });

    let executor = StageExecutor::new(Arc::new(registry), provider.clone());
    let runtime = ExecutionRuntime::new(config, executor);
    (runtime, provider)
}

fn build_single_node_plan() -> ExecutionPlan {
    let mut graph = DependencyGraph::new();
    let n1 = NodeId::from("1");
    graph.nodes.insert(n1.clone());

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

    ExecutionPlan::new(graph, schedule, tasks)
}

#[tokio::test]
async fn test_rc3_retry_exhaustion() {
    // 2 retries = 3 total attempts
    let (runtime, provider) = build_failing_runtime("500", 2).await;
    let plan = build_single_node_plan();
    let context = ExecutionContext::new(plan);
    let input = json!({ "code": "IDENTIFICATION DIVISION.\nPROGRAM-ID. HELLO." });

    let res = runtime.execute(context, &input).await;

    assert_eq!(res.state, ExecutionState::Failed);
    assert_eq!(res.metrics.retry_count, 2, "Expected 2 retries");
    assert_eq!(
        provider.call_count.load(Ordering::SeqCst),
        3,
        "Expected 3 total calls"
    );
    assert_eq!(res.artifacts.len(), 0, "No artifacts on failure");
}

#[tokio::test]
async fn test_rc3_invalid_json() {
    // 0 retries
    let (runtime, provider) = build_failing_runtime("invalid_json", 0).await;
    let plan = build_single_node_plan();
    let context = ExecutionContext::new(plan);
    let input = json!({ "code": "IDENTIFICATION DIVISION.\nPROGRAM-ID. HELLO." });

    let res = runtime.execute(context, &input).await;

    assert_eq!(res.state, ExecutionState::Failed);
    assert_eq!(res.metrics.retry_count, 0, "Expected 0 retries");
    assert_eq!(
        provider.call_count.load(Ordering::SeqCst),
        1,
        "Expected 1 total call"
    );
    assert_eq!(
        res.artifacts.len(),
        0,
        "No artifacts on failure due to invalid JSON parsing"
    );
}
