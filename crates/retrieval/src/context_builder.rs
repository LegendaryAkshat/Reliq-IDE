use chrono::Utc;
use std::sync::Arc;

use reliq_evidence_engine::{
    AuthorityKind, BundleId, CandidateEvidence, EvidenceBundle, EvidenceProvider,
    EvidenceProviderRegistry, EvidenceQuery, EvidenceRanker, EvidenceReference, EvidenceType,
    EvidenceValidator, RankingPolicy,
};
use reliq_knowledge::{Confidence, Provenance};
use reliq_knowledge_graph::schema::NodeId;
use reliq_knowledge_graph::store::GraphStore;

use crate::context::RetrievalContext;
use crate::fusion::{FusedResult, RetrievalArtifact};
use crate::manifest::RetrievalManifest;
use crate::metrics::RetrievalMetrics;
use crate::query::RetrievalQuery;

pub struct ContextBuilder {
    store: Arc<dyn GraphStore>,
}

struct GraphHitProvider {
    candidates: Vec<CandidateEvidence>,
}

#[async_trait::async_trait]
impl EvidenceProvider for GraphHitProvider {
    fn name(&self) -> &str {
        "graph-retrieval-hits"
    }

    fn supports_query(&self, _query: &EvidenceQuery) -> bool {
        true
    }

    async fn fetch_evidence(
        &self,
        _query: &EvidenceQuery,
    ) -> anyhow::Result<Vec<CandidateEvidence>> {
        Ok(self.candidates.clone())
    }
}

impl ContextBuilder {
    pub fn new(store: Arc<dyn GraphStore>) -> Self {
        Self { store }
    }

    pub async fn build(
        &self,
        query: &RetrievalQuery,
        manifest: RetrievalManifest,
        fused_results: Vec<FusedResult>,
        retrieved_results: &[crate::retriever::RetrievalResult],
    ) -> anyhow::Result<RetrievalContext> {
        let mut retrieved_nodes = Vec::new();
        let retrieved_edges = Vec::new();
        let mut retrieved_chunks = Vec::new();
        let mut retrieved_requirements = Vec::new();
        let mut retrieved_business_rules = Vec::new();
        let mut subgraph_nodes = Vec::new();
        let mut subgraph_edges = Vec::new();
        let mut candidates = Vec::new();

        for res in retrieved_results {
            for edge in &res.edges {
                if !subgraph_edges.contains(edge) {
                    subgraph_edges.push(edge.clone());
                }
            }
            for node in &res.nodes {
                if !subgraph_nodes.contains(node) {
                    subgraph_nodes.push(node.clone());
                }
                let prov = Provenance::new_system(
                    "retrieval",
                    "knowledge-graph",
                    &node.id.0,
                    "1.0",
                    "graph_retriever",
                );
                candidates.push(CandidateEvidence {
                    evidence_type: EvidenceType::Program,
                    description: format!("Graph node {}", node.id.0),
                    confidence: Confidence::deterministic(),
                    provenance: prov,
                    reference: EvidenceReference::Node(node.id.clone()),
                    authority_kind: AuthorityKind::Code,
                });
            }
        }

        for fused in fused_results {
            match fused.artifact {
                RetrievalArtifact::Node(node_id) => {
                    if let Ok(Some(node)) = self.store.get_node(&node_id) {
                        if node
                            .labels
                            .iter()
                            .any(|l| l.to_lowercase() == "requirement")
                        {
                            let uuid_str = node_id.0.split(':').next_back().unwrap_or(&node_id.0);
                            if let Ok(u) = uuid::Uuid::parse_str(uuid_str)
                                && let Ok(Some(doc)) =
                                    self.store.get_document(&reliq_knowledge::DocumentId(u))
                            {
                                retrieved_requirements.push(doc);
                            }
                        } else if node
                            .labels
                            .iter()
                            .any(|l| l.to_lowercase() == "businessrule")
                        {
                            retrieved_business_rules.push(node.clone());
                        }
                        retrieved_nodes.push(node);
                        let prov = Provenance::new_system(
                            "retrieval",
                            "knowledge-graph",
                            &node_id.0,
                            "1.0",
                            "fused_result",
                        );
                        candidates.push(CandidateEvidence {
                            evidence_type: EvidenceType::Program,
                            description: format!("Fused node {}", node_id.0),
                            confidence: Confidence::new(
                                fused.score.clamp(0.0, 1.0),
                                "fusion",
                                "fused",
                            ),
                            provenance: prov,
                            reference: EvidenceReference::Node(NodeId::new(node_id.0.clone())),
                            authority_kind: AuthorityKind::Code,
                        });
                    }
                }
                RetrievalArtifact::Chunk(chunk_id) => {
                    if let Ok(Some(chunk)) = self.store.get_chunk(&chunk_id) {
                        retrieved_chunks.push(chunk);
                    }
                }
                RetrievalArtifact::Document(doc_id) => {
                    if let Ok(Some(doc)) = self.store.get_document(&doc_id) {
                        retrieved_requirements.push(doc);
                    }
                }
                _ => {}
            }
        }

        let mut registry = EvidenceProviderRegistry::new();
        registry.register(Arc::new(GraphHitProvider {
            candidates: candidates.clone(),
        }));
        let collector = reliq_evidence_engine::EvidenceCollector::new(registry);
        let evidence_query = EvidenceQuery {
            objective: query.objective.clone(),
            targets: query.targets.clone(),
            graph_scope: query.graph_scope.clone(),
            document_scope: query.document_scope.clone(),
            authority_filter: None,
            traversal: None,
            snapshot: query.snapshot,
        };
        let collected = collector
            .collect(&evidence_query)
            .await
            .unwrap_or(candidates);
        let (audited, conflicts, assumptions, unanswered) = EvidenceValidator::audit(collected);
        let ranked = EvidenceRanker::rank(audited, &RankingPolicy::default());

        let evidence_bundle = EvidenceBundle {
            id: BundleId::new(),
            bundle_version: 1,
            schema_version: "1.0.0".to_string(),
            generated_at: Utc::now(),
            query: evidence_query,
            findings: Vec::new(),
            evidence: ranked,
            conflicts,
            assumptions,
            unanswered_questions: unanswered,
            provenance: Provenance::new_system(
                "context_builder",
                "retrieval",
                "Evidence Bundle",
                "1.0",
                "generation",
            ),
            confidence: Confidence::deterministic(),
        };

        let retrieval_metrics = RetrievalMetrics {
            nodes_visited: subgraph_nodes.len(),
            edges_traversed: subgraph_edges.len(),
            documents_searched: retrieved_requirements.len(),
            chunks_retrieved: retrieved_chunks.len(),
            graph_depth: query.traversal.as_ref().map(|t| t.max_depth).unwrap_or(1),
        };

        Ok(RetrievalContext {
            manifest,
            evidence_bundle,
            retrieved_nodes,
            retrieved_edges,
            retrieved_chunks,
            retrieved_requirements,
            retrieved_business_rules,
            subgraph_nodes,
            subgraph_edges,
            retrieval_metrics,
        })
    }
}
