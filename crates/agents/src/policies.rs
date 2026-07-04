/// Reusable retry policies for LLM and agent execution.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum RetryPolicy {
    /// No retries.
    Never,
    /// Fixed number of retries with no backoff.
    Fixed(usize),
    /// Exponential backoff up to a maximum number of retries.
    Exponential(usize),
    /// Retry immediately.
    Immediate(usize),
    /// Rely on the underlying provider's default retry behavior.
    #[default]
    ProviderDefault,
}

/// Timeout policies for execution scopes.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(clippy::enum_variant_names)]
pub enum TimeoutPolicy {
    /// Timeout per individual task execution.
    PerTask(std::time::Duration),
    /// Timeout for an entire stage of execution.
    PerStage(std::time::Duration),
    /// Global execution timeout.
    PerExecution(std::time::Duration),
}
