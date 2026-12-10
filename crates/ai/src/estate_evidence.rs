//! Sync bridge: retrieval hits → evidence-engine candidates → ranked bundle summary.

use reliq_evidence_engine::{
    AuthorityKind, CandidateEvidence, EvidenceRanker, EvidenceReference, EvidenceType,
    EvidenceValidator, RankingPolicy,
};
use reliq_knowledge::{Confidence, Provenance};
use reliq_knowledge_graph::schema::NodeId;

use crate::retrieval::{AnswerBlock, RetrievalHit};

#[derive(Debug, Clone)]
pub struct EvidenceSummary {
    pub evidence_count: usize,
    pub conflict_count: usize,
    pub ranked_descriptions: Vec<String>,
    pub context_prefix: String,
}

fn hit_evidence_type(kind: &str) -> EvidenceType {
    match kind.to_lowercase().as_str() {
        "copybook" | "cpy" => EvidenceType::Copybook,
        "jcl_job" | "jcl_step" | "jcl" | "job" => EvidenceType::Jcl,
        "table" | "db2" | "sql_include" => EvidenceType::Db2Table,
        "business_rule" | "rule" => EvidenceType::BusinessRule,
        "paragraph" => EvidenceType::Paragraph,
        _ => EvidenceType::Program,
    }
}

/// Build and audit evidence from retrieval hits (production wiring of evidence-engine).
pub fn build_evidence_summary(hits: &[RetrievalHit], blocks: &[AnswerBlock]) -> EvidenceSummary {
    let mut candidates = Vec::new();
    for h in hits {
        let prov = Provenance::new_system(
            "estate-retrieval",
            "reliq-ai",
            &h.citation,
            "1.0",
            "hybrid_retrieval",
        );
        let reference = if h.id.contains(':') {
            EvidenceReference::Node(NodeId::new(&h.id))
        } else if !h.citation.is_empty() {
            EvidenceReference::External(h.citation.clone())
        } else {
            EvidenceReference::External(h.label.clone())
        };
        candidates.push(CandidateEvidence {
            evidence_type: hit_evidence_type(&h.kind),
            description: if h.detail.is_empty() {
                format!("{} ({})", h.label, h.citation)
            } else {
                format!(
                    "{} — {} [{}]",
                    h.label,
                    h.detail.chars().take(200).collect::<String>(),
                    h.citation
                )
            },
            confidence: Confidence::new(h.score.clamp(0.0, 1.0), "rrf", "retrieval hit"),
            provenance: prov,
            reference,
            authority_kind: AuthorityKind::Code,
        });
    }
    for b in blocks {
        for e in &b.evidences {
            let prov = Provenance::new_system(
                "answer-block",
                "reliq-ai",
                &e.citation,
                "1.0",
                "deterministic",
            );
            candidates.push(CandidateEvidence {
                evidence_type: EvidenceType::Program,
                description: format!(
                    "{}: {}",
                    b.program,
                    e.snippet.chars().take(160).collect::<String>()
                ),
                confidence: Confidence::new(b.score.clamp(0.0, 1.0), "answer_block", "citation"),
                provenance: prov,
                reference: EvidenceReference::External(e.citation.clone()),
                authority_kind: AuthorityKind::Code,
            });
        }
    }

    let (audited, conflicts, _assumptions, _unanswered) = EvidenceValidator::audit(candidates);
    let ranked = EvidenceRanker::rank(audited, &RankingPolicy::default());
    let ranked_descriptions: Vec<String> = ranked
        .iter()
        .take(12)
        .map(|r| r.link.description.clone())
        .collect();

    let mut context_prefix = String::from(
        "EVIDENCE BUNDLE (use ONLY these facts; cite file paths and program names from them):\n",
    );
    for (i, desc) in ranked_descriptions.iter().enumerate() {
        context_prefix.push_str(&format!("{}. {}\n", i + 1, desc));
    }
    if !conflicts.is_empty() {
        context_prefix.push_str("\nCONFLICTS DETECTED:\n");
        for c in &conflicts {
            context_prefix.push_str(&format!("- {}: {}\n", c.title, c.description));
        }
    }
    context_prefix.push_str(
        "\nIf evidence is insufficient, say \"No evidence found in the estate graph.\" Do not invent CALLS, READS, or dependencies.\n",
    );

    EvidenceSummary {
        evidence_count: ranked.len(),
        conflict_count: conflicts.len(),
        ranked_descriptions,
        context_prefix,
    }
}
