use crate::agent::PromptBuilder;
use crate::specialists::base::BasePromptBuilder;
use reliq_ai::provider::{Message, Role};
use serde_json::Value;

pub struct DependencyPromptBuilder {
    _base: BasePromptBuilder,
}

impl DependencyPromptBuilder {
    pub fn new() -> Self {
        Self {
            _base: BasePromptBuilder::new(),
        }
    }
}

impl Default for DependencyPromptBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl PromptBuilder for DependencyPromptBuilder {
    async fn build_prompt(&self, context: &Value) -> Result<Vec<Message>, anyhow::Error> {
        let system_msg = Message {
            role: Role::System,
            content: "You are an expert system analyzing dependencies based on retrieval graphs. Explain and organize the existing graph evidence. Respond strictly with JSON matching the DependencyAnalysis schema.".to_string(),
        };
        let user_msg = Message {
            role: Role::User,
            content: format!(
                "Please analyze the dependencies based on the following graph context:\n\n{}",
                context
            ),
        };
        Ok(vec![system_msg, user_msg])
    }
}
