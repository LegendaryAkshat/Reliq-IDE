use serde::{Deserialize, Serialize};
use crate::ranking::RetrievalRankingPolicy;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetrievalConfig {
    pub default_max_results: usize,
    pub cache_enabled: bool,
    pub default_ranking_policy: RetrievalRankingPolicy,
}

impl Default for RetrievalConfig {
    fn default() -> Self {
        Self {
            default_max_results: 50,
            cache_enabled: true,
            default_ranking_policy: RetrievalRankingPolicy::default(),
        }
    }
}
