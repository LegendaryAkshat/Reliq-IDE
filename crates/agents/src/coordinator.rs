//! End-to-end orchestration: reuse planning → runtime execution → memory persistence.

use std::collections::BTreeMap;
use std::sync::Arc;

use reliq_memory::{LastExecutionMetrics, MemoryError, MemoryService, RunRecord};
use reliq_planner::fingerprint::{
    ExecutionFingerprint, ExecutionFingerprintBuilder, FingerprintKnowledgeSnapshot,
};
use reliq_planner::graph::NodeId;
use reliq_planner::plan::{ExecutionPlan, PlanCanonicalSerializer};
use reliq_planner::reuse_planner::{ReusePlanner, ReusePlanningReport};
use serde_json::Value;
use sha2::{Digest, Sha256};

use reliq_ai::provider::LlmProvider;
use reliq_core::artifacts::PlanHash;

use crate::config::RuntimeConfig;
use crate::context::ExecutionContext;
use crate::executor::StageExecutor;
use crate::manifest::SDK_VERSION;
use crate::registry::AgentRegistry;
use crate::runtime::{ExecutionResult, ExecutionRuntime, ExecutionState};

/// Outcome of a coordinated execution pass.
pub struct ExecutionCoordinatorResult {
    /// Immutable runtime output.
    pub result: ExecutionResult,
    /// Reuse planning statistics.
    pub reuse_report: ReusePlanningReport,
}

/// Orchestrates reuse planning, runtime execution, and memory persistence.
pub struct ExecutionCoordinator;

impl ExecutionCoordinator {
    /// Plans reuse, executes the plan, and persists successful runs to memory.
    ///
    /// # Errors
    /// Returns an error if fingerprint construction or persistence fails.
    pub async fn execute(
        plan: ExecutionPlan,
        input: &Value,
        memory: Arc<MemoryService>,
        registry: Arc<AgentRegistry>,
        provider: Arc<dyn LlmProvider>,
        config: RuntimeConfig,
    ) -> Result<ExecutionCoordinatorResult, anyhow::Error> {
        let fingerprints = build_fingerprints(&plan, input, &registry)?;
        let (plan, reuse_report) = ReusePlanner::plan_reuse(plan, &fingerprints, memory.as_ref());

        let context = ExecutionContext::new(plan.clone());
        let executor = StageExecutor::new(registry, provider);
        let runtime = ExecutionRuntime::new(config, executor).with_memory_facade(memory.clone());

        let result = runtime.execute(context, input).await;

        if result.state == ExecutionState::Completed {
            persist_execution(&memory, &result, &plan)?;
        }

        memory.set_last_execution_metrics(LastExecutionMetrics {
            execution_state: format!("{:?}", result.state),
            tasks_reused: reuse_report.tasks_reused,
            tasks_executed: reuse_report.tasks_executed,
            tasks_skipped: reuse_report.tasks_skipped,
            fingerprint_misses: reuse_report.fingerprint_misses,
            cache_hits: result.metrics.reuse.cache_hits,
            artifacts_loaded: result.metrics.reuse.artifacts_loaded,
            stages_executed: result.metrics.execution.stages_executed,
            execution_id: Some(result.manifest.execution_id.to_string()),
        });

        Ok(ExecutionCoordinatorResult {
            result,
            reuse_report,
        })
    }
}

fn build_fingerprints(
    plan: &ExecutionPlan,
    input: &Value,
    registry: &AgentRegistry,
) -> Result<BTreeMap<NodeId, ExecutionFingerprint>, anyhow::Error> {
    let plan_hash = PlanHash::compute_with(plan, &PlanCanonicalSerializer);
    let input_hash = {
        let bytes = serde_json::to_vec(input).unwrap_or_default();
        let mut hasher = Sha256::new();
        hasher.update(bytes);
        hex::encode(hasher.finalize())
    };

    let mut map = BTreeMap::new();
    for (node_id, task) in &plan.tasks {
        if let Some(fp) = &task.fingerprint {
            map.insert(node_id.clone(), fp.clone());
            continue;
        }

        let agents = registry.resolve(&task.capability);
        let (prompt_version, schema_version) = agents
            .first()
            .map(|a| {
                let m = a.manifest();
                (m.prompt_version.clone(), m.schema_version.clone())
            })
            .unwrap_or_else(|| ("1.0.0".to_string(), "1.0.0".to_string()));

        let program_hash = format!("{}:{}", input_hash, node_id.0);
        let fp = ExecutionFingerprintBuilder::new()
            .program_hash(program_hash.into())
            .retrieval_context_hash("empty".into())
            .planner_version("1.0.0".into())
            .planner_config_hash("default".into())
            .plan_hash(plan_hash)
            .prompt_version(prompt_version.into())
            .schema_version(schema_version.into())
            .sdk_version(SDK_VERSION.into())
            .provider_version("1.0.0".into())
            .knowledge_snapshot(FingerprintKnowledgeSnapshot {
                version: "1".into(),
                canonicalizer_version: "1".into(),
                deduplicator_version: "1".into(),
                embedding_provider_version: "1".into(),
            })
            .build()?;
        map.insert(node_id.clone(), fp);
    }
    Ok(map)
}

fn persist_execution(
    memory: &MemoryService,
    result: &ExecutionResult,
    plan: &ExecutionPlan,
) -> Result<(), MemoryError> {
    let exec_id = result.manifest.execution_id;
    let plan_hash = result
        .manifest
        .plan_hash
        .map(|h| h.to_hex())
        .unwrap_or_default();

    let execution_fingerprints: Vec<(reliq_core::versions::ExecutionFingerprintId, String)> = plan
        .tasks
        .values()
        .filter_map(|t| {
            t.fingerprint.as_ref().map(|f| {
                (
                    f.to_id(),
                    serde_json::to_string(f).unwrap_or_else(|_| "{}".into()),
                )
            })
        })
        .collect();

    let manifest_json = serde_json::to_string(&result.manifest)
        .map_err(|e| MemoryError::Serialization(e.to_string()))?;

    memory.store_run(&RunRecord {
        execution_id: exec_id,
        plan_hash,
        manifest_json,
        created_at: chrono::Utc::now().to_rfc3339(),
        execution_fingerprints,
    })?;

    for (_, artifact) in result.artifacts.iter() {
        if artifact.manifest.execution_id != exec_id {
            continue;
        }
        if memory.store_artifact(artifact).is_err() {
            // Artifact may already exist from a prior run with the same fingerprint.
        }
    }

    Ok(())
}
