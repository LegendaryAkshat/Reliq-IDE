use async_trait::async_trait;
use std::sync::Arc;

use crate::evidence::{AuthorityKind, EvidenceReference, EvidenceType};
use crate::query::EvidenceQuery;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct CandidateEvidence {
    pub evidence_type: EvidenceType,
    pub description: String,
    pub confidence: reliq_knowledge::Confidence,
    pub provenance: reliq_knowledge::Provenance,
    pub reference: EvidenceReference,
    pub authority_kind: AuthorityKind,
}

#[async_trait]
pub trait EvidenceProvider: Send + Sync {
    fn name(&self) -> &str;
    fn supports_query(&self, query: &EvidenceQuery) -> bool;
    async fn fetch_evidence(&self, query: &EvidenceQuery)
    -> anyhow::Result<Vec<CandidateEvidence>>;
}

#[derive(Default, Clone)]
pub struct EvidenceProviderRegistry {
    providers: Vec<Arc<dyn EvidenceProvider>>,
}

impl EvidenceProviderRegistry {
    pub fn new() -> Self {
        Self {
            providers: Vec::new(),
        }
    }

    pub fn register(&mut self, provider: Arc<dyn EvidenceProvider>) {
        self.providers.push(provider);
    }

    pub fn get_providers_for_query(&self, query: &EvidenceQuery) -> Vec<Arc<dyn EvidenceProvider>> {
        self.providers
            .iter()
            .filter(|p| p.supports_query(query))
            .cloned()
            .collect()
    }
}
