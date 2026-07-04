//! Execution artifact and manifest types.
//!
//! These types now live in `reliq-core` so the planner, runtime, and memory
//! layers share a single representation. This module re-exports them for
//! backward compatibility within the agents crate.

pub use reliq_core::artifacts::{
    ArtifactId, ArtifactManifest, ExecutionId, ExecutionManifest, ExecutionTrace, ImmutableArtifact,
};

/// The current Agent SDK version. Recorded in every execution trace
/// so that replays can identify which SDK surface produced the result.
pub const SDK_VERSION: &str = "1.0.0";
