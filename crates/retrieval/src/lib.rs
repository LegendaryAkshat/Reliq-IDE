#![allow(clippy::all)]
pub mod cache;
pub mod config;
pub mod context;
pub mod context_builder;
pub mod errors;
pub mod filters;
pub mod fusion;
pub mod graph;
pub mod ids;
pub mod keyword;
pub mod manifest;
pub mod metrics;
pub mod orchestrator;
pub mod plan;
pub mod planner;
pub mod query;
pub mod ranking;
pub mod registry;
pub mod retriever;

pub use cache::{ContextCache, FusionCache, QueryCache, RetrievalCache};
pub use config::RetrievalConfig;
pub use context::RetrievalContext;
pub use context_builder::ContextBuilder;
pub use errors::RetrievalError;
pub use filters::{
    AuthorityFilter, ComplianceFilter, DateFilter, LabelFilter, RbacFilter, RetrievalFilter,
    SnapshotFilter, TenantFilter,
};
pub use fusion::{
    FusedResult, FusionStrategy, RetrievalArtifact, RrfStrategy, WeightedFusionStrategy,
};
pub use graph::GraphRetriever;
pub use ids::{FilterId, FusionId, PipelineVersion, PlanVersion, RetrieverId, SchemaVersion};
pub use keyword::KeywordRetriever;
pub use manifest::{ExecutionStep, ExecutionTrace, RetrievalManifest};
pub use metrics::{OrchestrationMetrics, RetrievalMetrics, RetrievalStage, StageTiming};
pub use orchestrator::RetrievalOrchestrator;
pub use plan::{RetrievalFilterKind, RetrievalPlan};
pub use planner::RetrievalPlanner;
pub use query::{RetrievalIntent, RetrievalQuery};
pub use ranking::{RetrievalRanker, RetrievalRankingPolicy};
pub use registry::{FilterRegistry, FusionRegistry, Registry, RetrieverRegistry};
pub use retriever::{RetrievalCapability, RetrievalResult, Retriever};

#[cfg(test)]
mod tests {
    use super::*;
    use reliq_knowledge_graph::schema::NodeId;
    use reliq_knowledge_graph::sqlite_store::SqliteGraphStore;
    use std::sync::Arc;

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
        assert!(
            plan.required_capabilities
                .contains(&RetrievalCapability::Graph)
        );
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
        let ranked = RetrievalRanker::rank(
            vec![res_b.clone(), res_a.clone()],
            &RetrievalRankingPolicy::default(),
        );
        assert_eq!(ranked[0].artifact.to_key(), "node:prog:A");
        assert_eq!(ranked[1].artifact.to_key(), "node:prog:B");
    }
}
