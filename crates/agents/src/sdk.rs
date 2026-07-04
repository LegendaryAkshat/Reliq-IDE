//! Official RELIQ Agent SDK — ADR-0038
//!
//! This module is the **only** public API surface for agent development.
//! Everything outside `reliq-agents` is considered an SDK consumer:
//!
//! - Enterprise plugins
//! - Internal plugins
//! - Future specialist agents
//! - Community extensions
//! - Testing harnesses
//!
//! All consumers **must** depend only on types exported from this module
//! and **never** on internal modules directly.
//!
//! # SDK Surface
//!
//! | Category       | Type                    |
//! |---------------|-------------------------|
//! | Core Trait    | [`Agent`]               |
//! | Builders      | [`ContextBuilder`], [`PromptBuilder`] |
//! | Output        | [`AgentResult`], [`AgentDiagnostics`], [`ScientificObservation`] |
//! | Identity      | [`AgentManifest`]       |
//! | Parsing       | [`JsonResponseParser`], [`SchemaValidator`] |
//! | Observability | [`ExecutionTrace`], [`ExecutionManifest`] |

// Core agent trait and result types
pub use crate::agent::{
    Agent, AgentDiagnostics, AgentManifest, AgentResult, ContextBuilder, PromptBuilder,
    ScientificObservation,
};

// Base parsing infrastructure
pub use crate::specialists::base::{JsonResponseParser, SchemaValidator};

// Execution observability and auditability
pub use crate::manifest::{ArtifactManifest, ExecutionManifest, ExecutionTrace, ImmutableArtifact};
