//! End-to-end retry integration test.
#![allow(clippy::field_reassign_with_default)]
use serde_json::json;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use reliq_agents::agent::{Agent, AgentDiagnostics, AgentManifest, AgentResult};
use reliq_agents::config::RuntimeConfig;
use reliq_agents::context::ExecutionContext;
use reliq_agents::executor::StageExecutor;
use reliq_agents::policies::RetryPolicy;
use reliq_agents::registry::AgentRegistry;
use reliq_agents::runtime::{ExecutionRuntime, ExecutionState};

use reliq_planner::graph::{DependencyGraph, NodeId};
use reliq_planner::plan::ExecutionPlan;
use reliq_planner::task::{AgentCapability, ExecutionTask, ExecutionTaskMode, PlannedTask};

struct FailingAgent {
    attempts: Arc<AtomicUsize>,
}

#[async_trait::async_trait]
impl Agent for FailingAgent {
    fn manifest(&self) -> AgentManifest {
        AgentManifest {
            id: "failing_agent".to_string(),
            version: "1.0.0".to_string(),
            capability: AgentCapability::Explain,
            prompt_version: "1.0.0".to_string(),
            schema_version: "1.0.0".to_string(),
        }
    }

    async fn execute(
        &self,
        _input: &serde_json::Value,
        _provider: &dyn reliq_ai::provider::LlmProvider,
    ) -> Result<AgentResult, anyhow::Error> {
        let current = self.attempts.fetch_add(1, Ordering::SeqCst);
        if current < 2 {
            anyhow::bail!("Temporary failure");
        }

        #[allow(clippy::field_reassign_with_default)]
        let mut artifacts = HashMap::new();
        artifacts.insert("dummy_art".to_string(), json!({ "data": "success" }));
        Ok(AgentResult {
            artifacts,
            observations: vec![],
            structured_output: None,
            diagnostics: AgentDiagnostics::default(),
            trace: None,
        })
    }
}

struct DummyProvider;

#[async_trait::async_trait]
impl reliq_ai::provider::LlmProvider for DummyProvider {
    fn capabilities(&self) -> reliq_ai::provider::ProviderCapabilities {
        reliq_ai::provider::ProviderCapabilities::default()
    }

    async fn chat(
        &self,
        _request: reliq_ai::provider::CompletionRequest,
    ) -> Result<reliq_ai::provider::CompletionResponse, reliq_ai::error::AiError> {
        Ok(reliq_ai::provider::CompletionResponse {
            content: "dummy".to_string(),
            usage: reliq_ai::provider::TokenUsage::default(),
            model: "dummy".to_string(),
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
            content: "dummy".to_string(),
            usage: reliq_ai::provider::TokenUsage::default(),
            model: "dummy".to_string(),
            finish_reason: Some("stop".to_string()),
            request_id: None,
            latency_ms: 10,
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
async fn test_retry_policy_recovers() {
    let mut config = RuntimeConfig::default();
    config.retry_policy = RetryPolicy::Fixed(3);

    let attempts = Arc::new(AtomicUsize::new(0));
    let agent = FailingAgent {
        attempts: attempts.clone(),
    };

    let mut registry = AgentRegistry::new();
    registry.register(Arc::new(agent));

    let provider = Arc::new(DummyProvider);

    let executor = StageExecutor::new(registry.into(), provider);
    let runtime = ExecutionRuntime::new(config, executor);

    let mut graph = DependencyGraph::new();
    let n1 = NodeId::from("task1");
    graph.nodes.insert(n1.clone());

    let mut tasks = std::collections::BTreeMap::new();
    tasks.insert(
        n1.clone(),
        planned(
            "task1",
            AgentCapability::Explain,
            ExecutionTaskMode::Execute,
        ),
    );

    let plan = ExecutionPlan::new(graph, vec![n1], tasks);
    let context = ExecutionContext::new(plan);

    let input = json!({});
    let result = runtime.execute(context, &input).await;

    assert_eq!(result.state, ExecutionState::Completed);
    assert_eq!(attempts.load(Ordering::SeqCst), 3);
    assert_eq!(result.metrics.retry_count, 2);
    assert_eq!(result.metrics.attempts, 3);
}

#[tokio::test]
async fn test_retry_policy_fails_after_max() {
    let mut config = RuntimeConfig::default();
    config.retry_policy = RetryPolicy::Fixed(1);

    let attempts = Arc::new(AtomicUsize::new(0));
    let agent = FailingAgent {
        attempts: attempts.clone(),
    };

    let mut registry = AgentRegistry::new();
    registry.register(Arc::new(agent));

    let provider = Arc::new(DummyProvider);

    let executor = StageExecutor::new(registry.into(), provider);
    let runtime = ExecutionRuntime::new(config, executor);

    let mut graph = DependencyGraph::new();
    let n1 = NodeId::from("task1");
    graph.nodes.insert(n1.clone());

    let mut tasks = std::collections::BTreeMap::new();
    tasks.insert(
        n1.clone(),
        planned(
            "task1",
            AgentCapability::Explain,
            ExecutionTaskMode::Execute,
        ),
    );

    let plan = ExecutionPlan::new(graph, vec![n1], tasks);
    let context = ExecutionContext::new(plan);

    let input = json!({});
    let result = runtime.execute(context, &input).await;

    assert_eq!(result.state, ExecutionState::Failed);
    assert_eq!(attempts.load(Ordering::SeqCst), 2);
    assert_eq!(result.metrics.retry_count, 1);
    assert_eq!(result.metrics.attempts, 2);
}
