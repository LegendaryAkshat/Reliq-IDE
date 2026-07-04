//! Canonical plan hashing.
//!
//! The canonical `PlanHash`, `HashAlgorithm`, and `CanonicalSerialize` types now
//! live in `reliq-core` so that the planner, runtime, and memory layers share a
//! single representation. This module re-exports them for backward compatibility.

pub use reliq_core::artifacts::{CanonicalSerialize, HashAlgorithm, PlanHash};
