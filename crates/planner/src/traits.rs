//! Planner-facing traits for reuse resolution.

use reliq_core::artifacts::ArtifactId;

use crate::fingerprint::ExecutionFingerprint;

/// Resolves whether a previously produced artifact can be reused for a task
/// with the given execution fingerprint.
///
/// Implementations live outside the planner (e.g. the memory layer) so the
/// planner stays free of persistence concerns. The planner only performs a
/// pure translation from lookup results into task modes.
pub trait ReuseLookup: Send + Sync {
    /// Returns the id of a reusable artifact if one exists for `fingerprint`.
    fn lookup(&self, fingerprint: &ExecutionFingerprint) -> Option<ArtifactId>;
}
