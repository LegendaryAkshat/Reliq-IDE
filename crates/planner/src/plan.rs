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

/// A canonical serializer for `ExecutionPlan`, separating serialization
/// from the domain model itself.
pub struct PlanCanonicalSerializer;

impl reliq_core::artifacts::CanonicalSerializer<ExecutionPlan> for PlanCanonicalSerializer {
    fn canonical_bytes(&self, value: &ExecutionPlan) -> Vec<u8> {
        let mut s = String::new();
        let mut push = |field: &str| {
            s.push_str(field);
            s.push('\n');
        };

        push("ExecutionPlanV1");

        push("GraphNodes:");
        for node in &value.graph.nodes {
            push(&node.0);
        }

        push("GraphEdges:");
        for edge in &value.graph.edges {
            push(&format!("{}->{}", edge.0.0, edge.1.0));
        }

        push("Schedule:");
        for node in &value.schedule {
            push(&node.0);
        }

        push("Tasks:");
        for (node_id, task) in &value.tasks {
            push(&node_id.0);
            push(&task.task.name);
            push(&task.capability.to_string());
            let mode_str = match &task.mode {
                crate::task::ExecutionTaskMode::Execute => "Execute".to_string(),
                crate::task::ExecutionTaskMode::Skip => "Skip".to_string(),
                crate::task::ExecutionTaskMode::Reuse { artifact_id } => {
                    format!("Reuse({artifact_id})")
                }
            };
            push(&mode_str);
            if let Some(fp) = &task.fingerprint {
                push(&fp.to_id().to_string());
            } else {
                push("NoFingerprint");
            }
        }

        s.into_bytes()
    }
}
