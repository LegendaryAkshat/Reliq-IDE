use crate::fusion::FusedResult;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetrievalRankingPolicy {
    pub graph_weight: f32,
    pub keyword_weight: f32,
    pub authority_weight: f32,
    pub freshness_weight: f32,
    pub confidence_weight: f32,
}

impl Default for RetrievalRankingPolicy {
    fn default() -> Self {
        Self {
            graph_weight: 0.3,
            keyword_weight: 0.3,
            authority_weight: 0.2,
            freshness_weight: 0.1,
            confidence_weight: 0.1,
        }
    }
}

pub struct RetrievalRanker;

impl RetrievalRanker {
    pub fn rank(
        mut results: Vec<FusedResult>,
        _policy: &RetrievalRankingPolicy,
    ) -> Vec<FusedResult> {
        results.sort_by(|a, b| {
            if let Some(ord) = b.score.partial_cmp(&a.score)
                && ord != std::cmp::Ordering::Equal
            {
                return ord;
            }

            let type_a = a.artifact.type_order_value();
            let type_b = b.artifact.type_order_value();
            if type_a != type_b {
                return type_a.cmp(&type_b);
            }

            a.artifact.to_key().cmp(&b.artifact.to_key())
        });

        results
    }
}
