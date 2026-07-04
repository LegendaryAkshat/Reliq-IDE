use crate::ids::{FusionId, PipelineVersion, PlanVersion};
use crate::query::RetrievalQuery;
use crate::ranking::RetrievalRankingPolicy;
use crate::retriever::RetrievalCapability;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RetrievalFilterKind {
    Authority,
    Snapshot,
    Date,
    Label,
    Rbac,
    Tenant,
    Compliance,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetrievalPlan {
    pub version: PlanVersion,
    pub pipeline_version: PipelineVersion,
    pub query: RetrievalQuery,
    pub required_capabilities: Vec<RetrievalCapability>,
    pub required_filters: Vec<RetrievalFilterKind>,
    pub ranking_policy: RetrievalRankingPolicy,
    pub fusion_strategy: FusionId,
}
