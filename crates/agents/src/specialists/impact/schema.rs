use serde::{Deserialize, Serialize};

/// The type of enterprise artifact affected by a change.
///
/// This enum is intentionally broad to support future enterprise systems.
/// Not all variants need to be populated immediately.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArtifactType {
    /// A COBOL, PL/I, or Assembler program.
    Program,
    /// A named paragraph within a COBOL program.
    Paragraph,
    /// A named section within a COBOL program.
    Section,
    /// A copybook (shared data definition).
    Copybook,
    /// A DB2 table or view.
    Db2Table,
    /// A DB2 cursor.
    Cursor,
    /// A CICS or IMS transaction.
    Transaction,
    /// A JCL job.
    Job,
    /// A JCL step within a job.
    Step,
    /// A dataset or file.
    File,
    /// An MQ queue.
    MqQueue,
    /// A CICS resource (map, program, etc.).
    CicsResource,
}

/// Severity classification for an impact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImpactSeverity {
    /// Change will cause failures if not addressed.
    Critical,
    /// Significant functional impact.
    High,
    /// Moderate impact, workarounds possible.
    Medium,
    /// Minor impact, low risk.
    Low,
    /// Informational only, no functional impact.
    Informational,
}

/// A single step in a propagation chain, modeling how impact
/// flows from one artifact to another with an explanation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropagationStep {
    /// The artifact at this step in the chain.
    pub artifact_id: String,
    /// The type of artifact.
    pub artifact_type: ArtifactType,
    /// Why impact propagates through this artifact.
    pub reason: String,
}

/// An artifact that is affected by a proposed change.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImpactedArtifact {
    /// The identifier of the affected artifact.
    pub artifact_id: String,
    /// The type of the affected artifact.
    pub artifact_type: ArtifactType,
    /// The severity of impact on this artifact.
    pub impact_severity: ImpactSeverity,
    /// Human-readable description of the impact.
    pub impact_description: String,
    /// Confidence in this impact assessment (0–10000 basis points).
    pub confidence_bps: u16,
    /// The full propagation chain from source to this artifact.
    pub propagation_path: Vec<PropagationStep>,
}

/// Complete result of an impact analysis.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImpactAnalysis {
    /// The target entity whose change is being analyzed.
    pub target_id: String,
    /// Affected programs.
    pub affected_programs: Vec<ImpactedArtifact>,
    /// Affected copybooks.
    pub affected_copybooks: Vec<ImpactedArtifact>,
    /// Affected DB2 tables.
    pub affected_db2_tables: Vec<ImpactedArtifact>,
    /// Affected JCL jobs.
    pub affected_jobs: Vec<ImpactedArtifact>,
    /// Total number of directly and transitively affected artifacts.
    pub total_impact_radius: usize,
    /// Overall risk assessment (0–10000 basis points).
    pub overall_risk_bps: u16,
}
