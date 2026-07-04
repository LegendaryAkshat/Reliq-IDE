use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum DependencyKind {
    Static,
    Inferred,
    Database,
    Copybook,
    CallGraph,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencyEdge {
    pub source: String,
    pub target: String,
    pub kind: DependencyKind,
    pub confidence_bps: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencyAnalysis {
    pub target_id: String,
    pub dependencies: Vec<DependencyEdge>,
    pub trace_confidence_bps: u16,
}
