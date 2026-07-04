use reliq_evidence_engine::ids::EvidenceId;
use reliq_planner::task::AgentCapability;
use reliq_retrieval::fusion::RetrievalArtifact;
use serde::{Deserialize, Serialize};

/// Strongly-typed evidence reference linking an EvidenceId to a RetrievalArtifact.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvidenceReference {
    pub evidence_id: EvidenceId,
    pub artifact: RetrievalArtifact,
    pub confidence_bps: u16,
}

/// Per-source confidence breakdown for a hypothesis.
/// Enables enterprise users to understand *why* confidence is at a given level.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfidenceBreakdown {
    /// Confidence contributed by the Explain agent.
    pub explain_bps: u16,
    /// Confidence contributed by the BusinessRule agent.
    pub rules_bps: u16,
    /// Confidence contributed by the Trace agent.
    pub trace_bps: u16,
    /// Confidence contributed by the DependencyAnalysis agent.
    pub dependency_bps: u16,
}

/// A ranked hypothesis produced by root cause analysis.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RcaHypothesis {
    /// Unique hypothesis identifier.
    pub hypothesis_id: String,
    /// Human-readable description of the hypothesis.
    pub description: String,
    /// Composite confidence score (0–10000 basis points).
    pub confidence_bps: u16,
    /// Per-source confidence breakdown.
    pub source_breakdown: ConfidenceBreakdown,
    /// Evidence supporting this hypothesis.
    pub supporting_evidence: Vec<EvidenceReference>,
    /// Evidence contradicting this hypothesis.
    pub contradicting_evidence: Vec<EvidenceReference>,
    /// Which upstream agent capabilities contributed to this hypothesis.
    pub source_capabilities: Vec<AgentCapability>,
}

/// A hypothesis that was explicitly eliminated during analysis.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EliminatedHypothesis {
    /// Unique hypothesis identifier.
    pub hypothesis_id: String,
    /// Human-readable description of the eliminated hypothesis.
    pub description: String,
    /// Reason for elimination.
    pub elimination_reason: String,
    /// Contradicting evidence that caused elimination.
    pub contradicting_evidence: Vec<EvidenceReference>,
}

/// Complete result of a root cause analysis.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RootCauseAnalysis {
    /// The target entity being analyzed.
    pub target_id: String,
    /// Hypotheses ranked by composite confidence (highest first).
    pub ranked_hypotheses: Vec<RcaHypothesis>,
    /// Hypotheses that were explicitly ruled out.
    pub eliminated_hypotheses: Vec<EliminatedHypothesis>,
    /// Final conclusion synthesizing all evidence.
    pub conclusion: String,
    /// Overall analysis confidence (0–10000 basis points).
    pub overall_confidence_bps: u16,
}
