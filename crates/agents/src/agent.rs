use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

/// Standardized observation model for deterministic scientific reasoning.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScientificObservation {
    /// The specific inference or deduction.
    pub inference: String,
    /// The evidence supporting the inference.
    pub evidence: Vec<String>,
    /// The resulting conclusion.
    pub conclusion: String,
}

/// Diagnostics returned by an agent.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AgentDiagnostics {
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
    pub confidence: Option<u16>, // 0..=10000 basis points
}

/// An immutable payload containing the complete result of an agent execution.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentResult {
    /// Generated artifacts.
    pub artifacts: HashMap<String, Value>,
    /// Scientific observations made during execution.
    pub observations: Vec<ScientificObservation>,
    /// Any structured JSON output requested from the agent.
    pub structured_output: Option<Value>,
    /// Diagnostics related to the agent execution.
    pub diagnostics: AgentDiagnostics,
    /// Execution trace for this agent run.
    pub trace: Option<crate::manifest::ExecutionTrace>,
}

// AgentCapability has been moved to reliq-planner::task

/// A manifest detailing an agent's versioning and capability.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentManifest {
    pub id: String,
    pub version: String,
    pub capability: reliq_planner::task::AgentCapability,
    pub prompt_version: String,
    pub schema_version: String,
}

/// Builds deterministic context for an agent execution.
#[async_trait::async_trait]
pub trait ContextBuilder: Send + Sync {
    async fn build_context(&self, input: &Value) -> Result<Value, anyhow::Error>;
}

/// Renders prompts using deterministic context.
#[async_trait::async_trait]
pub trait PromptBuilder: Send + Sync {
    async fn build_prompt(
        &self,
        context: &Value,
    ) -> Result<Vec<reliq_ai::provider::Message>, anyhow::Error>;
}

/// The orchestratable agent interface.
#[async_trait::async_trait]
pub trait Agent: Send + Sync {
    /// The manifest defining this agent.
    fn manifest(&self) -> AgentManifest;

    /// Executes the agent.
    /// Note that `ContextBuilder` and `PromptBuilder` are utilized internally by the agent implementation.
    async fn execute(
        &self,
        input: &Value,
        provider: &dyn reliq_ai::provider::LlmProvider,
    ) -> Result<AgentResult, anyhow::Error>;
}
