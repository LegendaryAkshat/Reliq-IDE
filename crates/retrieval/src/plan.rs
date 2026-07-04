use serde::{Deserialize, Serialize};
use crate::ids::{PlanVersion, PipelineVersion, FusionId};
use crate::query::RetrievalQuery;
use crate::retriever::RetrievalCapability;
use crate::ranking::RetrievalRankingPolicy;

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
