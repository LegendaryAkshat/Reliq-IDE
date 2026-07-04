//! Capability Matrix — Compile-time immutable registry of all agent capabilities.
//!
//! This is a **read-only manifest** used for introspection and documentation.
//! It does not replace the [`AgentRegistry`](crate::registry::AgentRegistry)
//! for runtime routing.

use reliq_planner::task::AgentCapability;

/// The lifecycle status of a capability within the platform.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapabilityStatus {
    /// Implemented and registered in the builtin registry.
    Active,
    /// Planned for a near-term phase.
    Pending,
    /// On the roadmap but not yet scheduled.
    Future,
}

/// A single entry in the capability matrix.
#[derive(Debug, Clone)]
pub struct CapabilityEntry {
    /// The capability identifier from the planner layer.
    pub capability: AgentCapability,
    /// The canonical agent ID that implements this capability.
    pub agent_id: &'static str,
    /// Current lifecycle status.
    pub status: CapabilityStatus,
}

/// The compile-time capability matrix enumerating every known agent capability.
///
/// This is deterministic, zero-allocation, and impossible to mutate at runtime.
pub const CAPABILITY_MATRIX: &[CapabilityEntry] = &[
    CapabilityEntry {
        capability: AgentCapability::Explain,
        agent_id: "explain_program_agent",
        status: CapabilityStatus::Active,
    },
    CapabilityEntry {
        capability: AgentCapability::BusinessRuleExtraction,
        agent_id: "reliq_business_rule_extraction",
        status: CapabilityStatus::Active,
    },
    CapabilityEntry {
        capability: AgentCapability::Trace,
        agent_id: "reliq_requirement_trace",
        status: CapabilityStatus::Active,
    },
    CapabilityEntry {
        capability: AgentCapability::DependencyAnalysis,
        agent_id: "reliq_dependency_analysis",
        status: CapabilityStatus::Active,
    },
    CapabilityEntry {
        capability: AgentCapability::RootCause,
        agent_id: "reliq_root_cause_analysis",
        status: CapabilityStatus::Active,
    },
    CapabilityEntry {
        capability: AgentCapability::Impact,
        agent_id: "reliq_impact_analysis",
        status: CapabilityStatus::Active,
    },
    CapabilityEntry {
        capability: AgentCapability::Modernization,
        agent_id: "reliq_modernization",
        status: CapabilityStatus::Future,
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capability_matrix_has_no_duplicate_capabilities() {
        let mut seen = std::collections::HashSet::new();
        for entry in CAPABILITY_MATRIX {
            assert!(
                seen.insert(entry.capability.to_string()),
                "Duplicate capability in matrix: {:?}",
                entry.capability
            );
        }
    }

    #[test]
    fn all_active_capabilities_have_agent_ids() {
        for entry in CAPABILITY_MATRIX {
            if entry.status == CapabilityStatus::Active {
                assert!(
                    !entry.agent_id.is_empty(),
                    "Active capability {:?} has no agent_id",
                    entry.capability
                );
            }
        }
    }
}
