use crate::query::EvidenceQuery;
use crate::provider::{CandidateEvidence, EvidenceProviderRegistry};

pub struct EvidenceCollector {
    registry: EvidenceProviderRegistry,
}

impl EvidenceCollector {
    pub fn new(registry: EvidenceProviderRegistry) -> Self {
        Self { registry }
    }

    pub async fn collect(&self, query: &EvidenceQuery) -> anyhow::Result<Vec<CandidateEvidence>> {
        let providers = self.registry.get_providers_for_query(query);
        let mut all_evidence = Vec::new();
        
        for provider in providers {
            match provider.fetch_evidence(query).await {
                Ok(evs) => {
                    all_evidence.extend(evs);
                }
                Err(e) => {
                    tracing::warn!("EvidenceProvider '{}' failed: {:?}", provider.name(), e);
                }
            }
        }
        
        Ok(all_evidence)
    }
}
