use crate::agent::ContextBuilder;
use crate::specialists::base::BaseContextBuilder;
use serde_json::Value;

pub struct RequirementContextBuilder {
    _base: BaseContextBuilder,
}

impl RequirementContextBuilder {
    pub fn new() -> Self {
        Self {
            _base: BaseContextBuilder::new(),
        }
    }
}

impl Default for RequirementContextBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl ContextBuilder for RequirementContextBuilder {
    async fn build_context(&self, input: &Value) -> Result<Value, anyhow::Error> {
        Ok(input.clone())
    }
}
