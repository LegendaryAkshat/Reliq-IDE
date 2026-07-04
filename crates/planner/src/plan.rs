use crate::graph::{DependencyGraph, NodeId};
use crate::task::PlannedTask;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// The immutable execution plan produced by the planner.
///
/// **Invariant**: The `ExecutionPlan` represents the final output of the planning phase.
/// It is consumed immutably by the execution runtime. Execution NEVER mutates this artifact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutionPlan {
    /// The deterministic dependency graph.
    pub graph: DependencyGraph,
    /// The deterministic topological schedule of nodes.
    pub schedule: Vec<NodeId>,
    /// The planned tasks mapped by `NodeId`.
    pub tasks: BTreeMap<NodeId, PlannedTask>,
}

impl ExecutionPlan {
    /// Creates a new execution plan from a dependency graph and its topological schedule.
    #[must_use]
    pub fn new(
        graph: DependencyGraph,
        schedule: Vec<NodeId>,
        tasks: BTreeMap<NodeId, PlannedTask>,
    ) -> Self {
        Self {
            graph,
            schedule,
            tasks,
        }
    }
}
