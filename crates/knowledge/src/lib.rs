pub mod confidence;
pub mod document;
pub mod errors;
pub mod ids;
pub mod provenance;
pub mod snapshot;
pub mod source;

// Re-exports
pub use confidence::Confidence;
pub use document::{Document, DocumentChunk};
pub use errors::KnowledgeError;
pub use ids::{
    AnnotationId, BusinessRuleId, ChunkId, DocumentId, EmbeddingId, EntityId, IncidentId,
    InvestigationId, RequirementId, RuleId, SnapshotId, TicketId,
};
pub use provenance::{HumanValidation, Provenance, ValidationStatus};
pub use snapshot::KnowledgeSnapshot;
pub use source::SourceType;
