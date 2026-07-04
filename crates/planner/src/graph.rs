use crate::diagnostics::PlannerDiagnosticCode;
use std::collections::{BTreeSet, HashMap, HashSet};

use serde::{Deserialize, Serialize};

/// A unique identifier for a node in the dependency graph.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct NodeId(pub String);

impl From<&str> for NodeId {
    fn from(s: &str) -> Self {
        Self(s.to_string())
    }
}

/// A dependency graph for task scheduling.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DependencyGraph {
    /// The set of nodes in the graph.
    pub nodes: BTreeSet<NodeId>,
    /// The edges connecting the nodes.
    pub edges: Vec<(NodeId, NodeId)>,
}

impl Default for DependencyGraph {
    fn default() -> Self {
        Self::new()
    }
}

impl DependencyGraph {
    /// Creates a new empty dependency graph.
    #[must_use]
    pub fn new() -> Self {
        Self {
            nodes: BTreeSet::new(),
            edges: Vec::new(),
        }
    }

    /// Validates the graph structure.
    ///
    /// **Invariant**: This validation must succeed fully before any scheduler traversal can begin.
    /// It explicitly guarantees:
    /// 1. No duplicate edges
    /// 2. All endpoints exist in the graph
    /// 3. No self-loops
    /// 4. No isolated nodes (if more than one node exists)
    /// 5. No cycles
    ///
    /// **Idempotency**: This validation never mutates the graph and produces identical results
    /// if run multiple times.
    /// # Errors
    /// Returns `PlannerDiagnosticCode::CyclicDependency` if a cycle is detected.
    pub fn validate(&self) -> Result<(), PlannerDiagnosticCode> {
        // Validation order as requested:
        // 1. duplicate nodes
        // (Handled partially by HashSet, but we assume structurally node logic is sound before this)
        // If we need to explicitly check duplicate nodes, it would happen at insertion time.
        // For validation of the graph object:

        // 2. duplicate edges
        let mut edge_set = HashSet::new();
        for edge in &self.edges {
            if !edge_set.insert(edge.clone()) {
                return Err(PlannerDiagnosticCode::DuplicateEdge {
                    from: edge.0.0.clone(),
                    to: edge.1.0.clone(),
                });
            }
        }

        // 3. endpoint existence
        for edge in &self.edges {
            if !self.nodes.contains(&edge.0) {
                return Err(PlannerDiagnosticCode::UnknownTaskReference(
                    edge.0.0.clone(),
                ));
            }
            if !self.nodes.contains(&edge.1) {
                return Err(PlannerDiagnosticCode::UnknownTaskReference(
                    edge.1.0.clone(),
                ));
            }
        }

        // 4. self-loops
        for edge in &self.edges {
            if edge.0 == edge.1 {
                return Err(PlannerDiagnosticCode::SelfLoop(edge.0.0.clone()));
            }
        }

        // 5. isolated nodes
        if !self.nodes.is_empty() {
            let mut connected = HashSet::new();
            for edge in &self.edges {
                connected.insert(&edge.0);
                connected.insert(&edge.1);
            }
            for node in &self.nodes {
                if !connected.contains(node) && self.nodes.len() > 1 {
                    // Node is isolated (unless graph only has 1 node and no edges)
                    return Err(PlannerDiagnosticCode::IsolatedNode(node.0.clone()));
                }
            }
        }

        // 6. DFS cycle detection
        let mut adj: HashMap<&NodeId, Vec<&NodeId>> = HashMap::new();
        for edge in &self.edges {
            adj.entry(&edge.0).or_default().push(&edge.1);
        }

        let mut visited = HashSet::new();
        let mut rec_stack = HashSet::new();

        for node in &self.nodes {
            if self.has_cycle(node, &adj, &mut visited, &mut rec_stack) {
                return Err(PlannerDiagnosticCode::CycleDetected);
            }
        }

        Ok(())
    }

    fn has_cycle<'a>(
        &self,
        node: &'a NodeId,
        adj: &HashMap<&'a NodeId, Vec<&'a NodeId>>,
        visited: &mut HashSet<&'a NodeId>,
        rec_stack: &mut HashSet<&'a NodeId>,
    ) -> bool {
        if !visited.contains(node) {
            visited.insert(node);
            rec_stack.insert(node);

            if let Some(neighbors) = adj.get(node) {
                for &neighbor in neighbors {
                    if !visited.contains(neighbor)
                        && self.has_cycle(neighbor, adj, visited, rec_stack)
                    {
                        return true;
                    }
                    if rec_stack.contains(neighbor) {
                        return true;
                    }
                }
            }
        }
        rec_stack.remove(node);
        false
    }

    /// Performs a deterministic topological sort of the graph.
    ///
    /// **Deterministic Output**: For a given set of nodes and edges, this method will always
    /// return the same topological ordering. It achieves this by iterating over nodes in a
    /// lexicographically sorted order (after collecting from the `HashSet`) for DFS initiation,
    /// and similarly sorting neighbors.
    ///
    /// Returns `Err` if a cycle is detected.
    /// # Errors
    /// Returns `PlannerDiagnosticCode::CyclicDependency` if the graph has a cycle.
    pub fn topological_sort(&self) -> Result<Vec<NodeId>, PlannerDiagnosticCode> {
        self.validate()?;

        let mut adj: HashMap<&NodeId, Vec<&NodeId>> = HashMap::new();
        for edge in &self.edges {
            adj.entry(&edge.0).or_default().push(&edge.1);
        }

        // Sort neighbors for determinism
        for neighbors in adj.values_mut() {
            neighbors.sort_by(|a, b| a.0.cmp(&b.0));
        }

        let mut visited = HashSet::new();
        let mut order = Vec::new();

        // Sort nodes for determinism
        let mut sorted_nodes: Vec<&NodeId> = self.nodes.iter().collect();
        sorted_nodes.sort_by(|a, b| a.0.cmp(&b.0));

        for node in sorted_nodes {
            if !visited.contains(node) {
                self.dfs_topo(node, &adj, &mut visited, &mut order);
            }
        }

        order.reverse();
        Ok(order.into_iter().cloned().collect())
    }

    fn dfs_topo<'a>(
        &self,
        node: &'a NodeId,
        adj: &HashMap<&'a NodeId, Vec<&'a NodeId>>,
        visited: &mut HashSet<&'a NodeId>,
        order: &mut Vec<&'a NodeId>,
    ) {
        visited.insert(node);
        if let Some(neighbors) = adj.get(node) {
            for &neighbor in neighbors {
                if !visited.contains(neighbor) {
                    self.dfs_topo(neighbor, adj, visited, order);
                }
            }
        }
        order.push(node);
    }
}
