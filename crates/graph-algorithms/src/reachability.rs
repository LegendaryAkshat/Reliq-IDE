use std::collections::{HashSet, VecDeque};
use reliq_knowledge_graph::{GraphStore, NodeId};

/// Check if there is a path from the start node to the end node in the graph
pub fn is_reachable(store: &dyn GraphStore, start: &NodeId, end: &NodeId) -> anyhow::Result<bool> {
    if start == end {
        return Ok(true);
    }

    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();

    visited.insert(start.clone());
    queue.push_back(start.clone());

    while let Some(curr) = queue.pop_front() {
        if &curr == end {
            return Ok(true);
        }

        if let Ok(neighbors) = store.get_neighbors(&curr) {
            for (_, node) in neighbors {
                if visited.insert(node.id.clone()) {
                    queue.push_back(node.id.clone());
                }
            }
        }
    }

    Ok(false)
}
