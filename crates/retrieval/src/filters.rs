use crate::fusion::FusedResult;
use crate::plan::RetrievalFilterKind;

pub trait RetrievalFilter: Send + Sync {
    fn name(&self) -> &str;
    fn filter_kind(&self) -> RetrievalFilterKind;
    fn apply(&self, results: Vec<FusedResult>) -> Vec<FusedResult>;
}

pub struct AuthorityFilter;
impl RetrievalFilter for AuthorityFilter {
    fn name(&self) -> &str {
        "AuthorityFilter"
    }
    fn filter_kind(&self) -> RetrievalFilterKind {
        RetrievalFilterKind::Authority
    }
    fn apply(&self, results: Vec<FusedResult>) -> Vec<FusedResult> {
        results.into_iter().filter(|r| r.score > 0.0).collect()
    }
}

pub struct SnapshotFilter;
impl RetrievalFilter for SnapshotFilter {
    fn name(&self) -> &str {
        "SnapshotFilter"
    }
    fn filter_kind(&self) -> RetrievalFilterKind {
        RetrievalFilterKind::Snapshot
    }
    fn apply(&self, results: Vec<FusedResult>) -> Vec<FusedResult> {
        results
    }
}

pub struct DateFilter;
impl RetrievalFilter for DateFilter {
    fn name(&self) -> &str {
        "DateFilter"
    }
    fn filter_kind(&self) -> RetrievalFilterKind {
        RetrievalFilterKind::Date
    }
    fn apply(&self, results: Vec<FusedResult>) -> Vec<FusedResult> {
        results
    }
}

pub struct LabelFilter;
impl RetrievalFilter for LabelFilter {
    fn name(&self) -> &str {
        "LabelFilter"
    }
    fn filter_kind(&self) -> RetrievalFilterKind {
        RetrievalFilterKind::Label
    }
    fn apply(&self, results: Vec<FusedResult>) -> Vec<FusedResult> {
        results
    }
}

pub struct RbacFilter;
impl RetrievalFilter for RbacFilter {
    fn name(&self) -> &str {
        "RbacFilter"
    }
    fn filter_kind(&self) -> RetrievalFilterKind {
        RetrievalFilterKind::Rbac
    }
    fn apply(&self, results: Vec<FusedResult>) -> Vec<FusedResult> {
        results
    }
}

pub struct TenantFilter;
impl RetrievalFilter for TenantFilter {
    fn name(&self) -> &str {
        "TenantFilter"
    }
    fn filter_kind(&self) -> RetrievalFilterKind {
        RetrievalFilterKind::Tenant
    }
    fn apply(&self, results: Vec<FusedResult>) -> Vec<FusedResult> {
        results
    }
}

pub struct ComplianceFilter;
impl RetrievalFilter for ComplianceFilter {
    fn name(&self) -> &str {
        "ComplianceFilter"
    }
    fn filter_kind(&self) -> RetrievalFilterKind {
        RetrievalFilterKind::Compliance
    }
    fn apply(&self, results: Vec<FusedResult>) -> Vec<FusedResult> {
        results
    }
}
