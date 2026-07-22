pub mod base;
pub mod business_rules;
pub mod dependency;
pub mod explain;
pub mod impact;
pub mod modernization;
pub mod requirement;
pub mod root_cause;

#[cfg(test)]
mod tests {
    use crate::specialists::base::{JsonResponseParser, SchemaValidator};
    use crate::specialists::explain::schema::ProgramExplanation;

    #[test]
    fn test_json_response_parser() {
        let raw = "Here is your JSON:\n```json\n{\"summary\": \"test\", \"purpose\": \"test\", \"inputs\": [], \"outputs\": [], \"dependencies\": [], \"business_processes\": []}\n```\nHope it helps!";
        let parsed = JsonResponseParser::parse(raw).unwrap();

        let validated: ProgramExplanation = SchemaValidator::validate(parsed).unwrap();
        assert_eq!(validated.summary, "test");
    }

    #[test]
    fn test_schema_validation_failure() {
        // Missing "summary" field
        let raw = "```json\n{\"purpose\": \"test\", \"inputs\": [], \"outputs\": [], \"dependencies\": [], \"business_processes\": []}\n```";
        let parsed = JsonResponseParser::parse(raw).unwrap();
        let result: Result<ProgramExplanation, _> = SchemaValidator::validate(parsed);
        assert!(
            result.is_err(),
            "Schema validation should fail for missing required fields"
        );
    }

    #[test]
    fn test_malformed_provider_response() {
        let raw = "Here is your response but I forgot to write JSON!";
        let result = JsonResponseParser::parse(raw);
        assert!(
            result.is_err(),
            "JSON parser should fail when no JSON block is present"
        );
    }

    #[tokio::test]
    async fn test_prompt_determinism() {
        use crate::agent::{ContextBuilder, PromptBuilder};
        use crate::specialists::explain::context::ExplainContextBuilder;
        use crate::specialists::explain::prompt::ExplainPromptBuilder;
        use serde_json::json;

        let input = json!({
            "code": "PRINT 'HELLO WORLD'",
            "language": "COBOL"
        });

        let ctx_builder = ExplainContextBuilder::new();
        let prompt_builder = ExplainPromptBuilder::new();

        let ctx1 = ctx_builder.build_context(&input).await.unwrap();
        let prompt1 = prompt_builder.build_prompt(&ctx1).await.unwrap();

        let ctx2 = ctx_builder.build_context(&input).await.unwrap();
        let prompt2 = prompt_builder.build_prompt(&ctx2).await.unwrap();

        assert_eq!(
            prompt1, prompt2,
            "Prompt generation must be completely deterministic for identical context"
        );
    }

    #[tokio::test]
    async fn test_prompt_version_regression() {
        use crate::agent::Agent;
        use crate::specialists::explain::agent::ExplainProgramAgent;

        let agent = ExplainProgramAgent::default();
        let manifest = agent.manifest();

        assert_eq!(
            manifest.prompt_version, "1.0.0",
            "Prompt version regression: Version should be 1.0.0. If you changed the prompt, you MUST bump the version."
        );
    }
}
