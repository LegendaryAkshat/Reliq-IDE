use crate::schema::{GraphEdge, GraphNode, NodeId};
use crate::store::GraphStore;
use serde::{Deserialize, Serialize};
use std::collections::{HashSet, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TraversalDirection {
    Inbound,
    Outbound,
    Both,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraversalRequest {
    pub start_node: NodeId,
    pub max_depth: usize,
    pub direction: TraversalDirection,
    pub allowed_edge_types: Option<Vec<String>>,
    pub allowed_node_labels: Option<Vec<String>>,
}

impl TraversalRequest {
    pub fn new(start_node: NodeId) -> Self {
        Self {
            start_node,
            max_depth: 3,
            direction: TraversalDirection::Outbound,
            allowed_edge_types: None,
            allowed_node_labels: None,
        }
    }
}

pub trait TraversalStrategy {
    fn traverse(
        &self,
        store: &dyn GraphStore,
        request: &TraversalRequest,
    ) -> anyhow::Result<Vec<(GraphEdge, GraphNode)>>;
}

pub struct BfsTraversalStrategy;

impl TraversalStrategy for BfsTraversalStrategy {
    fn traverse(
        &self,
        store: &dyn GraphStore,
        request: &TraversalRequest,
    ) -> anyhow::Result<Vec<(GraphEdge, GraphNode)>> {
        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();
        let mut result = Vec::new();

        visited.insert(request.start_node.clone());
        queue.push_back((request.start_node.clone(), 0));

        while let Some((curr_id, depth)) = queue.pop_front() {
            if depth >= request.max_depth {
                continue;
            }

            let mut neighbors = Vec::new();

            // Fetch Outbound neighbors
            if (request.direction == TraversalDirection::Outbound
                || request.direction == TraversalDirection::Both)
                && let Ok(out_neighbors) = store.get_neighbors(&curr_id)
            {
                neighbors.extend(out_neighbors);
            }

            // Fetch Inbound neighbors
            if (request.direction == TraversalDirection::Inbound
                || request.direction == TraversalDirection::Both)
                && let Ok(in_neighbors) = store.get_inbound_neighbors(&curr_id)
            {
                neighbors.extend(in_neighbors);
            }

            for (edge, node) in neighbors {
                // Apply Edge Type Filter
                if let Some(ref allowed_types) = request.allowed_edge_types
                    && !allowed_types.contains(&edge.edge_type)
                {
                    continue;
                }

                // Apply Node Label Filter
                if let Some(ref allowed_labels) = request.allowed_node_labels {
                    let has_allowed_label = node.labels.iter().any(|l| allowed_labels.contains(l));
                    if !has_allowed_label {
                        continue;
                    }
                }

                result.push((edge.clone(), node.clone()));

                if visited.insert(node.id.clone()) {
                    queue.push_back((node.id.clone(), depth + 1));
                }
            }
        }

        Ok(result)
    }
}

pub struct DfsTraversalStrategy;

impl TraversalStrategy for DfsTraversalStrategy {
    fn traverse(
        &self,
        store: &dyn GraphStore,
        request: &TraversalRequest,
    ) -> anyhow::Result<Vec<(GraphEdge, GraphNode)>> {
        let mut visited = HashSet::new();
        let mut result = Vec::new();

        fn dfs(
            curr_id: &NodeId,
            depth: usize,
            store: &dyn GraphStore,
            request: &TraversalRequest,
            visited: &mut HashSet<NodeId>,
            result: &mut Vec<(GraphEdge, GraphNode)>,
        ) {
            if depth >= request.max_depth {
                return;
            }

            visited.insert(curr_id.clone());

            let mut neighbors = Vec::new();
            if (request.direction == TraversalDirection::Outbound
                || request.direction == TraversalDirection::Both)
                && let Ok(out_neighbors) = store.get_neighbors(curr_id)
            {
                neighbors.extend(out_neighbors);
            }
            if (request.direction == TraversalDirection::Inbound
                || request.direction == TraversalDirection::Both)
                && let Ok(in_neighbors) = store.get_inbound_neighbors(curr_id)
            {
                neighbors.extend(in_neighbors);
            }

            for (edge, node) in neighbors {
                if let Some(ref allowed_types) = request.allowed_edge_types
                    && !allowed_types.contains(&edge.edge_type)
                {
                    continue;
                }
                if let Some(ref allowed_labels) = request.allowed_node_labels
                    && !node.labels.iter().any(|l| allowed_labels.contains(l))
                {
                    continue;
                }

                result.push((edge.clone(), node.clone()));

                if !visited.contains(&node.id) {
                    dfs(&node.id, depth + 1, store, request, visited, result);
                }
            }
        }

        dfs(
            &request.start_node,
            0,
            store,
            request,
            &mut visited,
            &mut result,
        );
        Ok(result)
    }
}

pub struct TraversalEngine;

impl TraversalEngine {
    pub fn execute(
        store: &dyn GraphStore,
        request: &TraversalRequest,
        strategy: &dyn TraversalStrategy,
    ) -> anyhow::Result<Vec<(GraphEdge, GraphNode)>> {
        strategy.traverse(store, request)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::{GraphEdge, GraphNode, NodeId};
    use crate::sqlite_store::SqliteGraphStore;
    use reliq_knowledge::Provenance;
    use std::collections::HashMap;

    #[test]
    fn test_traversals() {
        let store = SqliteGraphStore::open_in_memory().unwrap();
        let prov = Provenance::new_system("test", "test", "test", "123", "manual");

        let n1 = NodeId::new("prog1");
        let n2 = NodeId::new("prog2");
        let n3 = NodeId::new("prog3");

        let mut session = store.begin_session().unwrap();
        session
            .insert_node(&GraphNode::new(
                n1.clone(),
                vec!["Program".to_string()],
                HashMap::new(),
                prov.clone(),
            ))
            .unwrap();
        session
            .insert_node(&GraphNode::new(
                n2.clone(),
                vec!["Program".to_string()],
                HashMap::new(),
                prov.clone(),
            ))
            .unwrap();
        session
            .insert_node(&GraphNode::new(
                n3.clone(),
                vec!["Copybook".to_string()],
                HashMap::new(),
                prov.clone(),
            ))
            .unwrap();

        session
            .insert_edge(&GraphEdge::new(
                n1.clone(),
                n2.clone(),
                "CALLS".to_string(),
                HashMap::new(),
                reliq_knowledge::Confidence::deterministic(),
                prov.clone(),
            ))
            .unwrap();
        session
            .insert_edge(&GraphEdge::new(
                n2.clone(),
                n3.clone(),
                "INCLUDES".to_string(),
                HashMap::new(),
                reliq_knowledge::Confidence::deterministic(),
                prov.clone(),
            ))
            .unwrap();
        session.commit().unwrap();

        // 1. BFS Outbound
        let req_bfs = TraversalRequest {
            start_node: n1.clone(),
            max_depth: 2,
            direction: TraversalDirection::Outbound,
            allowed_edge_types: None,
            allowed_node_labels: None,
        };
        let res_bfs = TraversalEngine::execute(&store, &req_bfs, &BfsTraversalStrategy).unwrap();
        assert_eq!(res_bfs.len(), 2);
        assert_eq!(res_bfs[0].1.id, n2);
        assert_eq!(res_bfs[1].1.id, n3);

        // 2. DFS with Edge Type Filter
        let req_dfs = TraversalRequest {
            start_node: n1.clone(),
            max_depth: 2,
            direction: TraversalDirection::Outbound,
            allowed_edge_types: Some(vec!["CALLS".to_string()]),
            allowed_node_labels: None,
        };
        let res_dfs = TraversalEngine::execute(&store, &req_dfs, &DfsTraversalStrategy).unwrap();
        assert_eq!(res_dfs.len(), 1);
        assert_eq!(res_dfs[0].1.id, n2);
    }
}
