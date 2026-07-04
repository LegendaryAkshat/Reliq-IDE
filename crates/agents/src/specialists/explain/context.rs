use crate::agent::ContextBuilder;
use crate::specialists::base::BaseContextBuilder;
use serde_json::Value;

pub struct ExplainContextBuilder {
    _base: BaseContextBuilder,
}

impl ExplainContextBuilder {
    pub fn new() -> Self {
        Self {
            _base: BaseContextBuilder::new(),
        }
    }
}

impl Default for ExplainContextBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl ContextBuilder for ExplainContextBuilder {
    async fn build_context(&self, input: &Value) -> Result<Value, anyhow::Error> {
        Ok(input.clone())
    }
}
