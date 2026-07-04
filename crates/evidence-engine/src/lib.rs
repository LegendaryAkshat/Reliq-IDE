pub mod bundle;
pub mod cache;
pub mod collector;
pub mod evidence;
pub mod explanation;
pub mod ids;
pub mod provenance;
pub mod provider;
pub mod query;
pub mod ranking;
pub mod validator;

// Re-exports
pub use bundle::{EvidenceBundle, Finding};
pub use cache::{BundleCache, EvidenceCache, QueryCache, RankingCache};
pub use collector::EvidenceCollector;
pub use evidence::{AuthorityKind, AuthorityScore, EvidenceLink, EvidenceReference, EvidenceType};
pub use explanation::EvidenceExplanation;
pub use ids::{BundleId, ConflictId, EvidenceId, FindingId};
pub use provenance::{ProvenanceGraph, ProvenanceNode};
pub use provider::{CandidateEvidence, EvidenceProvider, EvidenceProviderRegistry};
pub use query::EvidenceQuery;
pub use ranking::{EvidenceRanker, RankedEvidence, RankingExplanation, RankingPolicy};
pub use validator::{
    Assumption, AuditedEvidence, Conflict, EvidenceStatus, EvidenceValidator, UnansweredQuestion,
};

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use reliq_knowledge::{Confidence, Provenance};
    use reliq_knowledge_graph::schema::NodeId;
    use std::sync::Arc;

    struct MockEvidenceProvider;

    #[async_trait::async_trait]
    impl EvidenceProvider for MockEvidenceProvider {
        fn name(&self) -> &str {
            "MockProvider"
        }

        fn supports_query(&self, _query: &EvidenceQuery) -> bool {
            true
        }

        async fn fetch_evidence(
            &self,
            _query: &EvidenceQuery,
        ) -> anyhow::Result<Vec<CandidateEvidence>> {
            let prov = Provenance::new_system("test", "test", "test", "123", "manual");
            Ok(vec![
                CandidateEvidence {
                    evidence_type: EvidenceType::Requirement,
                    description: "Requirement details: age limit is 18 years".to_string(),
                    confidence: Confidence::deterministic(),
                    provenance: prov.clone(),
                    reference: EvidenceReference::External("http://example.com".to_string()),
                    authority_kind: AuthorityKind::Requirement,
                },
                CandidateEvidence {
                    evidence_type: EvidenceType::Program,
                    description: "COBOL check: age limit is 21 years".to_string(),
                    confidence: Confidence::deterministic(),
                    provenance: prov.clone(),
                    reference: EvidenceReference::Node(NodeId::new("ATMWITDL")),
                    authority_kind: AuthorityKind::Code,
                },
                CandidateEvidence {
                    evidence_type: EvidenceType::Requirement,
                    description: "Stale Requirement info".to_string(),
                    confidence: Confidence::new(0.5, "manual", "stale details"),
                    provenance: prov.clone(),
                    reference: EvidenceReference::External("http://stale-ref.com".to_string()),
                    authority_kind: AuthorityKind::Requirement,
                },
                CandidateEvidence {
                    evidence_type: EvidenceType::Requirement,
                    description: "Missing ref info".to_string(),
                    confidence: Confidence::deterministic(),
                    provenance: prov,
                    reference: EvidenceReference::External("".to_string()),
                    authority_kind: AuthorityKind::Requirement,
                },
            ])
        }
    }

    #[tokio::test]
    async fn test_evidence_pipeline() {
        let mut registry = EvidenceProviderRegistry::new();
        registry.register(Arc::new(MockEvidenceProvider));
        let collector = EvidenceCollector::new(registry);

        let query = EvidenceQuery {
            objective: "Test objective".to_string(),
            targets: vec![NodeId::new("ATMWITDL")],
            graph_scope: vec![],
            document_scope: vec![],
            authority_filter: None,
            traversal: None,
            snapshot: None,
        };

        let candidates = collector.collect(&query).await.unwrap();
        println!("CANDIDATES: {:#?}", candidates);
        assert_eq!(candidates.len(), 4);

        let (audited, conflicts, assumptions, unanswered) = EvidenceValidator::audit(candidates);
        println!("AUDITED: {:#?}", audited);
        println!("CONFLICTS: {:#?}", conflicts);
        assert_eq!(audited.len(), 4);
        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0].title, "Age Limit Contradiction");
        assert_eq!(assumptions.len(), 1);
        assert_eq!(unanswered.len(), 1);

        let policy = RankingPolicy::default();
        let ranked = EvidenceRanker::rank(audited, &policy);
        assert_eq!(ranked.len(), 4);
        assert!(ranked[0].explanation.final_score > ranked[1].explanation.final_score);
        assert_eq!(ranked[0].link.authority_kind, AuthorityKind::Requirement);

        let explanation = EvidenceExplanation::explain(&ranked[0], true, &conflicts);
        assert!(explanation.rank_rationale.contains("Ranked first"));

        let mut prov_graph = ProvenanceGraph::new();
        let node_a = ProvenanceNode {
            id: "req_node".to_string(),
            system: "confluence".to_string(),
            identifier: "CONF-123".to_string(),
            method: "human_asserted".to_string(),
        };
        let node_b = ProvenanceNode {
            id: "code_node".to_string(),
            system: "git".to_string(),
            identifier: "commit_abc".to_string(),
            method: "ast_deterministic".to_string(),
        };
        prov_graph.add_node(node_a.clone());
        prov_graph.add_node(node_b.clone());
        prov_graph.add_edge("req_node".to_string(), "code_node".to_string());

        let lineage = prov_graph.trace_lineage("req_node");
        assert_eq!(lineage.len(), 2);
        assert_eq!(lineage[0], node_a);
        assert_eq!(lineage[1], node_b);

        let cache = BundleCache::new();
        let mock_bundle = EvidenceBundle {
            id: BundleId::new(),
            bundle_version: 1,
            schema_version: "1.0".to_string(),
            generated_at: Utc::now(),
            query: query.clone(),
            findings: vec![],
            evidence: ranked,
            conflicts,
            assumptions,
            unanswered_questions: unanswered,
            provenance: Provenance::new_system("test", "test", "test", "123", "manual"),
            confidence: Confidence::deterministic(),
        };

        assert!(cache.get(&query).is_none());
        cache.insert(&query, mock_bundle.clone());
        let cached_bundle = cache.get(&query).unwrap();
        assert_eq!(cached_bundle.id, mock_bundle.id);
    }
}
