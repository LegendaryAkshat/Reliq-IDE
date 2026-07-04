use reliq_knowledge_graph::{GraphStore, NodeId};
use std::collections::{HashMap, HashSet};

/// Detect all simple cycles in the graph using DFS.
/// Returns a list of cycles where each cycle is represented as a sequence of NodeId.
pub fn detect_cycles(store: &dyn GraphStore) -> anyhow::Result<Vec<Vec<NodeId>>> {
    let nodes = store.get_all_nodes()?;
    let mut visited = HashSet::new();
    let mut rec_stack = HashSet::new();
    let mut path = Vec::new();
    let mut cycles = Vec::new();

    // Cache adjacency list for fast DFS traversal
    let mut adj = HashMap::new();
    for node in &nodes {
        let neighbors = store.get_neighbors(&node.id)?;
        adj.insert(node.id.clone(), neighbors);
    }

    for node in &nodes {
        if !visited.contains(&node.id) {
            dfs_cycle(
                &node.id,
                &adj,
                &mut visited,
                &mut rec_stack,
                &mut path,
                &mut cycles,
            );
        }
    }

    Ok(cycles)
}

fn dfs_cycle(
    u: &NodeId,
    adj: &HashMap<
        NodeId,
        Vec<(
            reliq_knowledge_graph::schema::GraphEdge,
            reliq_knowledge_graph::schema::GraphNode,
        )>,
    >,
    visited: &mut HashSet<NodeId>,
    rec_stack: &mut HashSet<NodeId>,
    path: &mut Vec<NodeId>,
    cycles: &mut Vec<Vec<NodeId>>,
) {
    visited.insert(u.clone());
    rec_stack.insert(u.clone());
    path.push(u.clone());

    if let Some(neighbors) = adj.get(u) {
        for (_, node) in neighbors {
            let v = &node.id;
            if rec_stack.contains(v) {
                // Cycle detected! Reconstruct cycle path
                if let Some(pos) = path.iter().position(|x| x == v) {
                    let mut cycle = path[pos..].to_vec();
                    cycle.push(v.clone()); // Close the cycle loop
                    cycles.push(cycle);
                }
            } else if !visited.contains(v) {
                dfs_cycle(v, adj, visited, rec_stack, path, cycles);
            }
        }
    }

    path.pop();
    rec_stack.remove(u);
}

#[cfg(test)]
mod tests {
    use super::*;
    use reliq_knowledge::Provenance;
    use reliq_knowledge_graph::schema::{GraphEdge, GraphNode, NodeId};
    use reliq_knowledge_graph::sqlite_store::SqliteGraphStore;
    use std::collections::HashMap;

    #[test]
    fn test_algorithms() {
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
                vec!["Program".to_string()],
                HashMap::new(),
                prov.clone(),
            ))
            .unwrap();

        // Create cycle: n1 -> n2 -> n3 -> n1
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
                "CALLS".to_string(),
                HashMap::new(),
                reliq_knowledge::Confidence::deterministic(),
                prov.clone(),
            ))
            .unwrap();
        session
            .insert_edge(&GraphEdge::new(
                n3.clone(),
                n1.clone(),
                "CALLS".to_string(),
                HashMap::new(),
                reliq_knowledge::Confidence::deterministic(),
                prov.clone(),
            ))
            .unwrap();
        session.commit().unwrap();

        // 1. Test cycle detection
        let cycles = detect_cycles(&store).unwrap();
        assert!(!cycles.is_empty());
        assert_eq!(cycles[0][0], n1);
        assert_eq!(cycles[0][3], n1);

        // 2. Test reachability
        assert!(crate::reachability::is_reachable(&store, &n1, &n3).unwrap());
        assert!(crate::reachability::is_reachable(&store, &n3, &n1).unwrap());

        // 3. Test Strongly Connected Components (SCC)
        let sccs = crate::components::find_sccs(&store).unwrap();
        assert_eq!(sccs.len(), 1); // All 3 nodes are in the same SCC
        assert_eq!(sccs[0].len(), 3);
    }
}
