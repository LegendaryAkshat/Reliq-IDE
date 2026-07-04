use crate::graph::NodeId;
use reliq_core::artifacts::ArtifactId;
use serde::{Deserialize, Serialize};
use std::fmt;

/// Capabilities supported by specialist agents.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AgentCapability {
    /// Explain a program or capability
    Explain,
    /// Extract business rules
    BusinessRuleExtraction,
    /// Trace requirements
    Trace,
    /// Analyze dependencies
    DependencyAnalysis,
    /// Analyze impact
    Impact,
    /// Root cause analysis
    RootCause,
    /// Code modernization
    Modernization,
    /// Custom capability
    Custom(String),
}

impl fmt::Display for AgentCapability {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Explain => write!(f, "Explain"),
            Self::BusinessRuleExtraction => write!(f, "BusinessRuleExtraction"),
            Self::Trace => write!(f, "Trace"),
            Self::DependencyAnalysis => write!(f, "DependencyAnalysis"),
            Self::Impact => write!(f, "Impact"),
            Self::RootCause => write!(f, "RootCause"),
            Self::Modernization => write!(f, "Modernization"),
            Self::Custom(c) => write!(f, "Custom({c})"),
        }
    }
}

/// An abstract representation of a task to be executed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutionTask {
    /// Name of the task
    pub name: String,
    /// Optional description of the task
    pub description: Option<String>,
}

/// How the runtime should treat a planned task.
///
/// The reuse planner is a pure translation pass that only sets this mode; it
/// never alters the DAG, schedule, task ordering, task ids, or capability
/// routing.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExecutionTaskMode {
    /// Execute the task normally.
    #[default]
    Execute,
    /// Reuse a previously produced artifact instead of executing.
    Reuse {
        /// The artifact to load in place of executing.
        artifact_id: ArtifactId,
    },
    /// Skip the task entirely.
    Skip,
}

/// A fully planned task, binding an execution task to a specific capability.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedTask {
    /// The unique node id in the graph
    pub task_id: NodeId,
    /// The actual task to execute
    pub task: ExecutionTask,
    /// The capability required to execute this task
    pub capability: AgentCapability,
    /// How the runtime should treat this task (defaults to `Execute`).
    #[serde(default)]
    pub mode: ExecutionTaskMode,
    /// The full execution fingerprint that determines this task's output.
    pub fingerprint: Option<crate::fingerprint::ExecutionFingerprint>,
}
