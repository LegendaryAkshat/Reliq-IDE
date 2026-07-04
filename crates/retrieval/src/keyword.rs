use async_trait::async_trait;
use std::sync::Arc;

use crate::ids::RetrieverId;
use crate::query::RetrievalQuery;
use crate::retriever::{RetrievalCapability, RetrievalResult, Retriever};
use reliq_knowledge_graph::store::GraphStore;

pub struct KeywordRetriever {
    store: Arc<dyn GraphStore>,
}

impl KeywordRetriever {
    pub fn new(store: Arc<dyn GraphStore>) -> Self {
        Self { store }
    }
}

#[async_trait]
impl Retriever for KeywordRetriever {
    fn name(&self) -> &str {
        "KeywordRetriever"
    }

    fn capability(&self) -> RetrievalCapability {
        RetrievalCapability::Keyword
    }

    async fn retrieve(&self, query: &RetrievalQuery) -> anyhow::Result<Vec<RetrievalResult>> {
        let tokens: Vec<String> = query
            .objective
            .to_lowercase()
            .split_whitespace()
            .map(|s| s.to_string())
            .collect();

        let mut matched_nodes = Vec::new();
        let mut matched_chunks = Vec::new();

        if let Ok(nodes) = self.store.get_all_nodes() {
            for node in nodes {
                let name = node.id.0.to_lowercase();
                let has_token = tokens.iter().any(|t| {
                    name.contains(t)
                        || node.labels.iter().any(|l| l.to_lowercase().contains(t))
                        || node.properties.iter().any(|(k, v)| {
                            k.to_lowercase().contains(t) || v.to_string().to_lowercase().contains(t)
                        })
                });
                if has_token {
                    matched_nodes.push(node);
                }
            }
        }

        if let Ok(chunks) = self.store.get_all_chunks() {
            for chunk in chunks {
                let has_token = tokens.iter().any(|t| {
                    chunk.raw_body.to_lowercase().contains(t)
                        || chunk
                            .summary
                            .as_ref()
                            .map(|s| s.to_lowercase().contains(t))
                            .unwrap_or(false)
                });
                if has_token {
                    matched_chunks.push(chunk);
                }
            }
        }

        Ok(vec![RetrievalResult {
            retriever: RetrieverId::new("KeywordRetriever"),
            nodes: matched_nodes,
            edges: Vec::new(),
            chunks: matched_chunks,
            score: 1.0,
        }])
    }
}
