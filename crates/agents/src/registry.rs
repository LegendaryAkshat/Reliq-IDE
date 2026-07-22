use crate::agent::Agent;
use reliq_planner::task::AgentCapability;
use std::collections::HashMap;
use std::sync::Arc;

/// A registry that routes requests to appropriate specialist agents based on required capabilities.
#[derive(Default)]
pub struct AgentRegistry {
    agents: Vec<Arc<dyn Agent>>,
    capability_index: HashMap<AgentCapability, Vec<usize>>,
}

impl AgentRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers all built-in specialists to ensure deterministic startup.
    pub fn register_builtin_specialists(&mut self) {
        use crate::specialists::business_rules::agent::BusinessRuleExtractionAgent;
        use crate::specialists::dependency::agent::DependencyAnalysisAgent;
        use crate::specialists::explain::agent::ExplainProgramAgent;
        use crate::specialists::impact::agent::ImpactAnalysisAgent;
        use crate::specialists::modernization::agent::ModernizationAssessmentAgent;
        use crate::specialists::requirement::agent::RequirementTraceAgent;
        use crate::specialists::root_cause::agent::RootCauseAnalysisAgent;

        self.register(Arc::new(ExplainProgramAgent::default()));
        self.register(Arc::new(BusinessRuleExtractionAgent::default()));
        self.register(Arc::new(RequirementTraceAgent::default()));
        self.register(Arc::new(DependencyAnalysisAgent::default()));
        self.register(Arc::new(RootCauseAnalysisAgent::default()));
        self.register(Arc::new(ImpactAnalysisAgent::default()));
        self.register(Arc::new(ModernizationAssessmentAgent::default()));
    }

    /// Registers a new agent in the registry.
    pub fn register(&mut self, agent: Arc<dyn Agent>) {
        let index = self.agents.len();
        let cap = agent.manifest().capability;
        self.capability_index.entry(cap).or_default().push(index);
        self.agents.push(agent);
    }

    /// Resolves agents that can fulfill a specific capability.
    pub fn resolve(&self, capability: &AgentCapability) -> Vec<Arc<dyn Agent>> {
        self.capability_index
            .get(capability)
            .map(|indices| indices.iter().map(|&i| self.agents[i].clone()).collect())
            .unwrap_or_default()
    }
}
