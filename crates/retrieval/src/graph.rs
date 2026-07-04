use std::sync::Arc;
use async_trait::async_trait;

use reliq_knowledge_graph::store::GraphStore;
use crate::ids::RetrieverId;
use crate::query::RetrievalQuery;
use crate::retriever::{Retriever, RetrievalCapability, RetrievalResult};

pub struct GraphRetriever {
    store: Arc<dyn GraphStore>,
}

impl GraphRetriever {
    pub fn new(store: Arc<dyn GraphStore>) -> Self {
        Self { store }
    }
}

#[async_trait]
impl Retriever for GraphRetriever {
    fn name(&self) -> &str {
        "GraphRetriever"
    }

    fn capability(&self) -> RetrievalCapability {
        RetrievalCapability::Graph
    }

    async fn retrieve(&self, query: &RetrievalQuery) -> anyhow::Result<Vec<RetrievalResult>> {
        let strategy = reliq_knowledge_graph::traversal::BfsTraversalStrategy;
        let mut all_nodes = Vec::new();
        let mut all_edges = Vec::new();

        for target in &query.targets {
            if let Some(req) = &query.traversal {
                let mut custom_req = req.clone();
                custom_req.start_node = target.clone();
                if let Ok(res) = reliq_knowledge_graph::traversal::TraversalEngine::execute(
                    self.store.as_ref(),
                    &custom_req,
                    &strategy,
                ) {
                    for (edge, node) in res {
                        if !all_nodes.contains(&node) {
                            all_nodes.push(node);
                        }
                        if !all_edges.contains(&edge) {
                            all_edges.push(edge);
                        }
                    }
                }
            } else {
                let req = reliq_knowledge_graph::traversal::TraversalRequest {
                    start_node: target.clone(),
                    max_depth: 1,
                    direction: reliq_knowledge_graph::traversal::TraversalDirection::Outbound,
                    allowed_edge_types: None,
                    allowed_node_labels: None,
                };
                if let Ok(res) = reliq_knowledge_graph::traversal::TraversalEngine::execute(
                    self.store.as_ref(),
                    &req,
                    &strategy,
                ) {
                    for (edge, node) in res {
                        if !all_nodes.contains(&node) {
                            all_nodes.push(node);
                        }
                        if !all_edges.contains(&edge) {
                            all_edges.push(edge);
                        }
                    }
                }
            }
        }

        Ok(vec![
            RetrievalResult {
                retriever: RetrieverId::new("GraphRetriever"),
                nodes: all_nodes,
                edges: all_edges,
                chunks: Vec::new(),
                score: 1.0,
            }
        ])
    }
}
