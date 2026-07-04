use thiserror::Error;

/// Planner diagnostic codes for validation failures.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PlannerDiagnosticCode {
    /// A task reference does not exist in the graph.
    #[error("Unknown task reference: {0}")]
    UnknownTaskReference(String),
    /// A node is duplicated.
    #[error("Duplicate node detected: {0}")]
    DuplicateNode(String),
    /// An edge is duplicated.
    #[error("Duplicate edge detected: {from} -> {to}")]
    DuplicateEdge {
        /// Source node
        from: String,
        /// Destination node
        to: String,
    },
    /// A self loop was detected.
    #[error("Self loop detected: {0}")]
    SelfLoop(String),
    /// A node is isolated.
    #[error("Isolated node detected: {0}")]
    IsolatedNode(String),
    /// A cycle was detected in the dependency graph.
    #[error("Cycle detected in graph")]
    CycleDetected,
}
