use crate::policies::{RetryPolicy, TimeoutPolicy};

/// Immutable configuration for the execution runtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeConfig {
    pub retry_policy: RetryPolicy,
    pub timeout_policy: TimeoutPolicy,
    pub parallelism: usize,

    // Feature switches
    pub enable_events: bool,
    pub enable_metrics: bool,
    pub enable_cache: bool,
    pub enable_tracing: bool,
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            retry_policy: RetryPolicy::ProviderDefault,
            timeout_policy: TimeoutPolicy::PerExecution(std::time::Duration::from_secs(3600)),
            parallelism: 1,
            enable_events: true,
            enable_metrics: true,
            enable_cache: true,
            enable_tracing: false,
        }
    }
}
