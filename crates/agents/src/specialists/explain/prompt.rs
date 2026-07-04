use crate::agent::PromptBuilder;
use crate::specialists::base::BasePromptBuilder;
use reliq_ai::provider::{Message, Role};
use serde_json::Value;

pub struct ExplainPromptBuilder {
    _base: BasePromptBuilder,
}

impl ExplainPromptBuilder {
    pub fn new() -> Self {
        Self {
            _base: BasePromptBuilder::new(),
        }
    }
}

impl Default for ExplainPromptBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl PromptBuilder for ExplainPromptBuilder {
    async fn build_prompt(&self, context: &Value) -> Result<Vec<Message>, anyhow::Error> {
        let system_msg = Message {
            role: Role::System,
            content: "You are an expert system explaining a program. Respond strictly with JSON matching the ProgramExplanation schema.".to_string(),
        };
        let user_msg = Message {
            role: Role::User,
            content: format!(
                "Please explain this program based on the context:\n\n{}",
                context
            ),
        };
        Ok(vec![system_msg, user_msg])
    }
}
