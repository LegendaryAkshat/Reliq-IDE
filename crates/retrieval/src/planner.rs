use crate::query::{RetrievalQuery, RetrievalIntent};
use crate::plan::{RetrievalPlan, RetrievalFilterKind};
use crate::ids::{PlanVersion, PipelineVersion, FusionId};
use crate::retriever::RetrievalCapability;
use crate::ranking::RetrievalRankingPolicy;

pub struct RetrievalPlanner {
    pipeline_version: PipelineVersion,
}

impl RetrievalPlanner {
    pub fn new(pipeline_version: PipelineVersion) -> Self {
        Self { pipeline_version }
    }

    pub fn plan(&self, query: RetrievalQuery) -> RetrievalPlan {
        let mut required_capabilities = Vec::new();
        let mut required_filters = Vec::new();
        
        match query.intent {
            RetrievalIntent::Explain => {
                required_capabilities.push(RetrievalCapability::Graph);
                required_capabilities.push(RetrievalCapability::Keyword);
                required_capabilities.push(RetrievalCapability::Requirements);
                required_capabilities.push(RetrievalCapability::BusinessRules);
                required_filters.push(RetrievalFilterKind::Authority);
                required_filters.push(RetrievalFilterKind::Label);
            }
            RetrievalIntent::ImpactAnalysis => {
                required_capabilities.push(RetrievalCapability::Graph);
                required_capabilities.push(RetrievalCapability::Keyword);
                required_filters.push(RetrievalFilterKind::Snapshot);
                required_filters.push(RetrievalFilterKind::Rbac);
            }
            RetrievalIntent::RootCauseAnalysis => {
                required_capabilities.push(RetrievalCapability::Graph);
                required_capabilities.push(RetrievalCapability::Incident);
                required_filters.push(RetrievalFilterKind::Date);
            }
            RetrievalIntent::RequirementTrace => {
                required_capabilities.push(RetrievalCapability::Requirements);
                required_capabilities.push(RetrievalCapability::Graph);
                required_filters.push(RetrievalFilterKind::Authority);
            }
            RetrievalIntent::DependencyAnalysis => {
                required_capabilities.push(RetrievalCapability::Graph);
                required_filters.push(RetrievalFilterKind::Label);
            }
            RetrievalIntent::Modernization => {
                required_capabilities.push(RetrievalCapability::Graph);
                required_capabilities.push(RetrievalCapability::BusinessRules);
                required_filters.push(RetrievalFilterKind::Compliance);
            }
            RetrievalIntent::BusinessRuleDiscovery => {
                required_capabilities.push(RetrievalCapability::BusinessRules);
                required_capabilities.push(RetrievalCapability::Requirements);
                required_filters.push(RetrievalFilterKind::Authority);
            }
            RetrievalIntent::InvestigationResume => {
                required_capabilities.push(RetrievalCapability::Sme);
                required_capabilities.push(RetrievalCapability::Tickets);
                required_filters.push(RetrievalFilterKind::Tenant);
            }
        }

        RetrievalPlan {
            version: PlanVersion::new(uuid::Uuid::new_v4().to_string()),
            pipeline_version: self.pipeline_version.clone(),
            query,
            required_capabilities,
            required_filters,
            ranking_policy: RetrievalRankingPolicy::default(),
            fusion_strategy: FusionId::new("rrf"),
        }
    }
}
