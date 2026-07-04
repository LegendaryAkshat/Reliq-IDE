pub mod ids;
pub mod source;
pub mod provenance;
pub mod document;
pub mod snapshot;
pub mod errors;
pub mod confidence;

// Re-exports
pub use ids::{DocumentId, ChunkId, EntityId, RuleId, InvestigationId, SnapshotId, EmbeddingId, RequirementId, BusinessRuleId, TicketId, IncidentId, AnnotationId};
pub use source::SourceType;
pub use provenance::{Provenance, HumanValidation, ValidationStatus};
pub use document::{Document, DocumentChunk};
pub use snapshot::KnowledgeSnapshot;
pub use errors::KnowledgeError;
pub use confidence::Confidence;
