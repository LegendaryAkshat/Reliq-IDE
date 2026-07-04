#![allow(clippy::all)]
pub mod errors;
pub mod config;
pub mod ids;
pub mod query;
pub mod plan;
pub mod metrics;
pub mod manifest;
pub mod context;
pub mod retriever;
pub mod registry;
pub mod planner;
pub mod orchestrator;
pub mod graph;
pub mod keyword;
pub mod fusion;
pub mod filters;
pub mod ranking;
pub mod context_builder;
pub mod cache;

pub use errors::RetrievalError;
pub use config::RetrievalConfig;
pub use ids::{RetrieverId, FilterId, FusionId, PlanVersion, PipelineVersion, SchemaVersion};
pub use query::{RetrievalIntent, RetrievalQuery};
pub use plan::{RetrievalPlan, RetrievalFilterKind};
pub use metrics::{RetrievalStage, StageTiming, RetrievalMetrics, OrchestrationMetrics};
pub use manifest::{ExecutionStep, ExecutionTrace, RetrievalManifest};
pub use context::RetrievalContext;
pub use retriever::{RetrievalCapability, RetrievalResult, Retriever};
pub use registry::{Registry, RetrieverRegistry, FilterRegistry, FusionRegistry};
pub use planner::RetrievalPlanner;
pub use orchestrator::RetrievalOrchestrator;
pub use graph::GraphRetriever;
pub use keyword::KeywordRetriever;
pub use fusion::{RetrievalArtifact, FusedResult, FusionStrategy, RrfStrategy, WeightedFusionStrategy};
pub use filters::{RetrievalFilter, AuthorityFilter, SnapshotFilter, DateFilter, LabelFilter, RbacFilter, TenantFilter, ComplianceFilter};
pub use ranking::{RetrievalRankingPolicy, RetrievalRanker};
pub use context_builder::ContextBuilder;
pub use cache::{QueryCache, RetrievalCache, FusionCache, ContextCache};

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use reliq_knowledge_graph::sqlite_store::SqliteGraphStore;
    use reliq_knowledge_graph::schema::NodeId;

    #[tokio::test]
    async fn test_registry_lifecycle() {
        let mut registry = RetrieverRegistry::new();
        let store = Arc::new(SqliteGraphStore::open_in_memory().unwrap());
        let gr = Arc::new(GraphRetriever::new(store.clone()));
        let id = RetrieverId::new("GraphRetriever");

        registry.register(id.clone(), gr);
        assert!(registry.contains(&id));

        registry.unregister(&id);
        assert!(!registry.contains(&id));
    }

    #[tokio::test]
    async fn test_planner_generation() {
        let planner = RetrievalPlanner::new(PipelineVersion::new("1.0.0"));
        let query = RetrievalQuery {
            intent: RetrievalIntent::Explain,
            objective: "ATM Withdrawal".to_string(),
            targets: vec![NodeId::new("prog:ATMWITDL")],
            graph_scope: vec![],
            document_scope: vec![],
            max_results: 10,
            traversal: None,
            snapshot: None,
        };
        let plan = planner.plan(query);
        assert_eq!(plan.pipeline_version.as_str(), "1.0.0");
        assert!(plan.required_capabilities.contains(&RetrievalCapability::Graph));
    }

    #[tokio::test]
    async fn test_stable_ordering() {
        let node_a = RetrievalArtifact::Node(NodeId::new("prog:A"));
        let node_b = RetrievalArtifact::Node(NodeId::new("prog:B"));

        let res_a = FusedResult {
            artifact: node_a,
            score: 0.5,
            contributing_retrievers: vec![],
        };
        let res_b = FusedResult {
            artifact: node_b,
            score: 0.5,
            contributing_retrievers: vec![],
        };

        // When scores are identical, stable sorting should sort alphabetically by identifier
        let ranked = RetrievalRanker::rank(vec![res_b.clone(), res_a.clone()], &RetrievalRankingPolicy::default());
        assert_eq!(ranked[0].artifact.to_key(), "node:prog:A");
        assert_eq!(ranked[1].artifact.to_key(), "node:prog:B");
    }
}
