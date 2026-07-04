use serde_json::Value;

/// Base logic for context builders.
#[derive(Default)]
pub struct BaseContextBuilder;

impl BaseContextBuilder {
    pub fn new() -> Self {
        Self
    }
}

/// Base logic for prompt builders.
#[derive(Default)]
pub struct BasePromptBuilder;

impl BasePromptBuilder {
    pub fn new() -> Self {
        Self
    }
}

/// Base JSON Response parser.
pub struct JsonResponseParser;

impl JsonResponseParser {
    pub fn parse(content: &str) -> Result<Value, anyhow::Error> {
        let json_start = content.find('{').unwrap_or(0);
        let json_end = content
            .rfind('}')
            .unwrap_or_else(|| content.len().saturating_sub(1))
            + 1;

        let cleaned = &content[json_start..json_end];
        let val = serde_json::from_str(cleaned)?;
        Ok(val)
    }
}

/// Base schema validator.
pub struct SchemaValidator;

impl SchemaValidator {
    pub fn validate<T: serde::de::DeserializeOwned>(value: Value) -> Result<T, anyhow::Error> {
        serde_json::from_value(value).map_err(Into::into)
    }
}
