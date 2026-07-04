use crate::agent::PromptBuilder;
use crate::specialists::base::BasePromptBuilder;
use reliq_ai::provider::{Message, Role};
use serde_json::Value;

pub struct BusinessRulesPromptBuilder {
    _base: BasePromptBuilder,
}

impl BusinessRulesPromptBuilder {
    pub fn new() -> Self {
        Self {
            _base: BasePromptBuilder::new(),
        }
    }
}

impl Default for BusinessRulesPromptBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl PromptBuilder for BusinessRulesPromptBuilder {
    async fn build_prompt(&self, context: &Value) -> Result<Vec<Message>, anyhow::Error> {
        let system_msg = Message {
            role: Role::System,
            content: "You are an expert system extracting business rules from code. Respond strictly with JSON matching the BusinessRuleExtraction schema.".to_string(),
        };
        let user_msg = Message {
            role: Role::User,
            content: format!(
                "Please extract business rules based on the following context:\n\n{}",
                context
            ),
        };
        Ok(vec![system_msg, user_msg])
    }
}
