use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

use crate::ids::{RetrieverId, FusionId, PipelineVersion, SchemaVersion};
use crate::plan::{RetrievalPlan, RetrievalFilterKind};
use crate::metrics::{OrchestrationMetrics, RetrievalStage};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionStep {
    pub stage: RetrievalStage,
    pub component: String,
    pub started_at: DateTime<Utc>,
    pub duration_ms: u64,
    pub result_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ExecutionTrace {
    pub steps: Vec<ExecutionStep>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetrievalManifest {
    pub plan: RetrievalPlan,
    pub retrievers_executed: Vec<RetrieverId>,
    pub fusion_strategy: FusionId,
    pub filters_applied: Vec<RetrievalFilterKind>,
    pub execution_metrics: OrchestrationMetrics,
    pub execution_trace: ExecutionTrace,
    pub pipeline_version: PipelineVersion,
    pub schema_version: SchemaVersion,
    pub generated_at: DateTime<Utc>,
}
