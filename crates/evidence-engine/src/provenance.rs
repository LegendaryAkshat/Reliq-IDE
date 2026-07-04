use std::collections::{HashMap, HashSet};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProvenanceNode {
    pub id: String,
    pub system: String,
    pub identifier: String,
    pub method: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct ProvenanceGraph {
    pub nodes: HashMap<String, ProvenanceNode>,
    pub edges: HashMap<String, Vec<String>>,
}

impl ProvenanceGraph {
    pub fn new() -> Self {
        Self {
            nodes: HashMap::new(),
            edges: HashMap::new(),
        }
    }

    pub fn add_node(&mut self, node: ProvenanceNode) {
        self.nodes.insert(node.id.clone(), node);
    }

    pub fn add_edge(&mut self, source: String, target: String) {
        self.edges.entry(source).or_default().push(target);
    }

    pub fn trace_lineage(&self, start_id: &str) -> Vec<ProvenanceNode> {
        let mut visited = HashSet::new();
        let mut path = Vec::new();
        self.dfs_trace(start_id, &mut visited, &mut path);
        path
    }

    fn dfs_trace(
        &self,
        curr: &str,
        visited: &mut HashSet<String>,
        path: &mut Vec<ProvenanceNode>,
    ) {
        if !visited.insert(curr.to_string()) {
            return;
        }
        if let Some(node) = self.nodes.get(curr) {
            path.push(node.clone());
        }
        if let Some(neighbors) = self.edges.get(curr) {
            for neighbor in neighbors {
                self.dfs_trace(neighbor, visited, path);
            }
        }
    }
}
