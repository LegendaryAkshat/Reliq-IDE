use crate::agent::ContextBuilder;
use crate::specialists::base::BaseContextBuilder;
use serde_json::Value;

pub struct DependencyContextBuilder {
    _base: BaseContextBuilder,
}

impl DependencyContextBuilder {
    pub fn new() -> Self {
        Self {
            _base: BaseContextBuilder::new(),
        }
    }
}

impl Default for DependencyContextBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl ContextBuilder for DependencyContextBuilder {
    async fn build_context(&self, input: &Value) -> Result<Value, anyhow::Error> {
        Ok(input.clone())
    }
}
