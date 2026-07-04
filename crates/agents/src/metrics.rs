use serde::{Deserialize, Serialize};
use std::time::Duration;

use crate::reuse_metrics::{ExecutionMetrics, ReuseMetrics};

/// Metrics captured during the lifecycle of an execution runtime.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct RuntimeMetrics {
    /// Aggregate metrics for work actually performed.
    pub execution: ExecutionMetrics,
    /// Aggregate metrics for work avoided via artifact reuse.
    pub reuse: ReuseMetrics,
    /// Total wall-clock time spent in the execution runtime.
    pub total_runtime: Duration,
    /// Time spent executing stages.
    pub stage_execution: Duration,
    /// Time spent constructing prompts.
    pub prompt_construction: Duration,
    /// Time spent serializing/deserializing data.
    pub serialization: Duration,
    /// Time spent waiting for the provider.
    pub provider_latency: Duration,
    /// Time spent post-processing responses.
    pub post_processing: Duration,
    /// Time spent creating artifacts.
    pub artifact_creation: Duration,
    /// Time spent waiting for retries.
    pub retry_delay: Duration,
    /// Number of retries executed.
    pub retry_count: usize,
    /// Number of timeouts hit.
    pub timeout_count: usize,
    /// Total task attempts made.
    pub attempts: usize,
}

impl RuntimeMetrics {
    pub fn new() -> Self {
        Self::default()
    }
}
