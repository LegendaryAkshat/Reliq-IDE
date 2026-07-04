use crate::agent::ContextBuilder;
use serde_json::Value;

/// Builds deterministic context for root cause analysis.
///
/// Per ADR-0039, this context builder consumes only immutable execution
/// artifacts produced by upstream stages. It never references concrete
/// specialist implementations.
///
/// **Validates** that required upstream artifacts are present and that
/// schema versions are compatible before constructing the LLM context.
#[derive(Default)]
pub struct RcaContextBuilder;

/// Required upstream artifact keys that must be present in input.
const REQUIRED_UPSTREAM_KEYS: &[&str] = &[
    "explain_output",
    "business_rules",
    "requirement_traces",
    "dependency_graph",
];

/// Required schema version fields for compatibility validation.
const REQUIRED_SCHEMA_VERSIONS: &[&str] = &[
    "explain_schema_version",
    "rules_schema_version",
    "trace_schema_version",
    "dependency_schema_version",
];

/// The schema version this context builder is compatible with.
const COMPATIBLE_SCHEMA_VERSION: &str = "1.0.0";

#[async_trait::async_trait]
impl ContextBuilder for RcaContextBuilder {
    async fn build_context(&self, input: &Value) -> Result<Value, anyhow::Error> {
        // 1. Validate required upstream artifacts are present
        for key in REQUIRED_UPSTREAM_KEYS {
            if input.get(*key).is_none() {
                return Err(anyhow::anyhow!(
                    "Missing required upstream artifact: '{}'. \
                     RCA requires outputs from Explain, BusinessRuleExtraction, \
                     Trace, and DependencyAnalysis stages.",
                    key
                ));
            }
        }

        // 2. Validate schema version compatibility
        for key in REQUIRED_SCHEMA_VERSIONS {
            if let Some(version) = input
                .get(*key)
                .and_then(|v| v.as_str())
                .filter(|&v| v != COMPATIBLE_SCHEMA_VERSION)
            {
                return Err(anyhow::anyhow!(
                    "Schema version mismatch for '{}': expected '{}', got '{}'. \
                     Upstream agents may need to be re-executed with compatible versions.",
                    key,
                    COMPATIBLE_SCHEMA_VERSION,
                    version
                ));
            }
            // Missing version keys are acceptable — they default to compatible
        }

        // 3. Construct the deterministic context
        Ok(serde_json::json!({
            "symptom": input.get("symptom_description").cloned().unwrap_or(Value::Null),
            "explain_output": input["explain_output"],
            "business_rules": input["business_rules"],
            "requirement_traces": input["requirement_traces"],
            "dependency_graph": input["dependency_graph"],
        }))
    }
}
