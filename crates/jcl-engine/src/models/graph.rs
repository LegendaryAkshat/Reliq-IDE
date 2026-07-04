//! Enterprise dependency graph model.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::source::SourceSpan;

pub const NODE_TYPES: &[&str] = &[
    "Job",
    "Step",
    "PROC",
    "Program",
    "Dataset",
    "LoadLibrary",
    "PSB",
    "DBD",
    "Utility",
    "DD",
];

pub const RELATIONSHIP_TYPES: &[&str] = &[
    "EXECUTES",
    "USES",
    "READS",
    "WRITES",
    "PRODUCES",
    "CONSUMES",
    "LOADS",
    "CONTAINS",
    "INVOKES",
    "USES_PSB",
    "USES_DBD",
    "EXPANDS_TO",
    "RESOLVES_TO",
    "FOUND_IN",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphNode {
    pub id: String,
    pub label: String,
    pub node_type: String,
    pub properties: HashMap<String, serde_json::Value>,
    pub source: Option<SourceSpan>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphEdge {
    pub from_id: String,
    pub to_id: String,
    pub relationship: String,
    pub properties: HashMap<String, serde_json::Value>,
    pub source: Option<SourceSpan>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct JCLGraph {
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
}

impl JCLGraph {
    pub fn add_node(&mut self, node: GraphNode) {
        if !self.nodes.iter().any(|n| n.id == node.id) {
            self.nodes.push(node);
        }
    }

    pub fn add_edge(&mut self, edge: GraphEdge) {
        self.edges.push(edge);
    }
}
