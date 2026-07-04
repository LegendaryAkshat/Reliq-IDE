//! Composed execution and reuse metrics.
//!
//! Metrics are split into [`ExecutionMetrics`] (work actually performed) and
//! [`ReuseMetrics`] (work avoided by reusing cached artifacts). Composing them
//! scales more cleanly into future phases than a single flat struct.

use serde::{Deserialize, Serialize};

/// Metrics describing work performed by the runtime.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutionMetrics {
    /// Number of stages actually executed.
    pub stages_executed: usize,
    /// Total execution wall-clock time in milliseconds.
    pub total_execution_ms: u64,
    /// Total tokens consumed across executed stages.
    pub total_tokens_used: usize,
}

/// Metrics describing work avoided through artifact reuse.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReuseMetrics {
    /// Number of fingerprint cache hits.
    pub cache_hits: usize,
    /// Number of artifacts loaded from cache.
    pub artifacts_loaded: usize,
    /// Estimated execution time saved in milliseconds.
    pub execution_saved_ms: u64,
    /// Estimated tokens saved by reuse.
    pub estimated_tokens_saved: usize,
}
