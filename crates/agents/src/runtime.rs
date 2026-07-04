use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;

use crate::agent::AgentDiagnostics;
use crate::context::{ArtifactStore, ExecutionContext};
// Removed unused import
use crate::config::RuntimeConfig;
use crate::events::ExecutionHook;
use crate::executor::StageExecutor;
use crate::manifest::ExecutionManifest;
use crate::metrics::RuntimeMetrics;
use reliq_memory::MemoryFacade;
use reliq_planner::task::ExecutionTaskMode;

/// Current state of execution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExecutionState {
    Created,
    Initializing,
    Running,
    Waiting,
    Completed,
    Failed,
    Cancelled,
    TimedOut,
}

/// The exclusive immutable output of the execution runtime.
pub struct ExecutionResult {
    pub state: ExecutionState,
    pub artifacts: ArtifactStore,
    pub manifest: ExecutionManifest,
    pub metrics: RuntimeMetrics,
    pub diagnostics: Vec<AgentDiagnostics>,
}

/// Orchestrates execution of an `ExecutionPlan`.
pub struct ExecutionRuntime {
    pub config: RuntimeConfig,
    pub executor: StageExecutor,
    hooks: Vec<Arc<dyn ExecutionHook>>,
    /// Facade used to resolve reusable artifacts. The runtime depends on the
    /// facade (not concrete repositories), so logging, metrics, authorization,
    /// or distributed caching can be added without changing the runtime.
    memory: Option<Arc<dyn MemoryFacade>>,
}

impl ExecutionRuntime {
    /// Creates a new execution runtime.
    pub fn new(config: RuntimeConfig, executor: StageExecutor) -> Self {
        Self {
            config,
            executor,
            hooks: Vec::new(),
            memory: None,
        }
    }

    /// Attaches a memory facade used to resolve reuse artifacts.
    #[must_use]
    pub fn with_memory_facade(mut self, memory: Arc<dyn MemoryFacade>) -> Self {
        self.memory = Some(memory);
        self
    }

    /// Registers a synchronous execution hook.
    pub fn register_hook(&mut self, hook: Arc<dyn ExecutionHook>) {
        self.hooks.push(hook);
    }

    /// Executes the plan synchronously stage-by-stage based on the topological schedule.
    /// This strictly avoids mutating the `ExecutionPlan` which remains immutable in `ExecutionContext`.
    pub async fn execute(self, mut context: ExecutionContext, input: &Value) -> ExecutionResult {
        let mut metrics = RuntimeMetrics::new();
        let mut diagnostics = Vec::new();

        // 1. Cooperative cancellation checkpoint before execution
        if context.cancellation_token.is_cancelled() {
            return Self::build_result(ExecutionState::Cancelled, context, metrics, diagnostics);
        }

        // 2. Before execution hooks
        for hook in &self.hooks {
            if hook.before_execution().await.is_err() {
                return Self::build_result(ExecutionState::Failed, context, metrics, diagnostics);
            }
        }

        // 3. Stage loop
        let schedule = context.plan.schedule.clone();
        for node in &schedule {
            // Cooperative cancellation checkpoint before stage
            if context.cancellation_token.is_cancelled() {
                return Self::build_result(
                    ExecutionState::Cancelled,
                    context,
                    metrics,
                    diagnostics,
                );
            }

            let stage_id = node.0.clone();

            // Before stage hooks
            for hook in &self.hooks {
                if hook.before_stage(&stage_id).await.is_err() {
                    return Self::build_result(
                        ExecutionState::Failed,
                        context,
                        metrics,
                        diagnostics,
                    );
                }
            }

            let (capability, mode) = match context.plan.tasks.get(node) {
                Some(planned_task) => (planned_task.capability.clone(), planned_task.mode.clone()),
                None => {
                    // Task not planned properly, fail stage
                    return Self::build_result(
                        ExecutionState::Failed,
                        context,
                        metrics,
                        diagnostics,
                    );
                }
            };

            match mode {
                ExecutionTaskMode::Skip => {
                    // Skipped nodes produce no artifacts and no execution cost.
                    diagnostics.push(AgentDiagnostics::default());
                }
                ExecutionTaskMode::Reuse { artifact_id } => {
                    match self.load_reused_artifact(node, &artifact_id, &mut context) {
                        Ok(()) => {
                            metrics.reuse.cache_hits += 1;
                            metrics.reuse.artifacts_loaded += 1;
                            diagnostics.push(AgentDiagnostics::default());
                        }
                        Err(e) => {
                            println!("Stage {stage_id} reuse failed with error: {e:?}");
                            return Self::build_result(
                                ExecutionState::Failed,
                                context,
                                metrics,
                                diagnostics,
                            );
                        }
                    }
                }
                ExecutionTaskMode::Execute => {
                    // Execute Stage via StageExecutor
                    match self
                        .executor
                        .execute(node, &mut context, &capability, input)
                        .await
                    {
                        Ok(()) => {
                            metrics.execution.stages_executed += 1;
                            diagnostics.push(AgentDiagnostics::default());
                        }
                        Err(e) => {
                            println!("Stage {stage_id} failed with error: {e:?}");
                            return Self::build_result(
                                ExecutionState::Failed,
                                context,
                                metrics,
                                diagnostics,
                            );
                        }
                    }
                }
            }

            // Cooperative cancellation checkpoint after stage
            if context.cancellation_token.is_cancelled() {
                return Self::build_result(
                    ExecutionState::Cancelled,
                    context,
                    metrics,
                    diagnostics,
                );
            }

            // After stage hooks
            for hook in &self.hooks {
                if hook.after_stage(&stage_id).await.is_err() {
                    return Self::build_result(
                        ExecutionState::Failed,
                        context,
                        metrics,
                        diagnostics,
                    );
                }
            }
        }

        // 4. After execution hooks
        for hook in &self.hooks {
            if hook.after_execution().await.is_err() {
                return Self::build_result(ExecutionState::Failed, context, metrics, diagnostics);
            }
        }

        let state = ExecutionState::Completed;
        Self::build_result(state, context, metrics, diagnostics)
    }

    /// Loads a reusable artifact via the memory facade and stores it into the
    /// context under the conventional `{node}:{artifact_type}` key.
    fn load_reused_artifact(
        &self,
        node: &reliq_planner::graph::NodeId,
        artifact_id: &reliq_core::artifacts::ArtifactId,
        context: &mut ExecutionContext,
    ) -> Result<(), anyhow::Error> {
        let memory = self
            .memory
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("reuse requested but no memory facade is configured"))?;
        let artifact = memory
            .load_artifact(artifact_id)
            .map_err(|e| anyhow::anyhow!("failed to load reuse artifact {artifact_id}: {e}"))?;
        let key = format!("{}:{}", node.0, artifact.manifest.artifact_type);
        context.artifacts.store(key, artifact);
        Ok(())
    }

    fn build_result(
        state: ExecutionState,
        context: ExecutionContext,
        metrics: RuntimeMetrics,
        diagnostics: Vec<AgentDiagnostics>,
    ) -> ExecutionResult {
        ExecutionResult {
            state,
            artifacts: context.artifacts,
            manifest: context.manifest,
            metrics,
            diagnostics,
        }
    }
}
