use crate::agent::ContextBuilder;
use serde_json::Value;

/// Builds deterministic context for impact analysis.
///
/// Per ADR-0039, consumes only immutable execution artifacts from upstream
/// stages. Requires dependency analysis output, and optionally consumes
/// requirement traces and business rules for richer impact assessment.
#[derive(Default)]
pub struct ImpactContextBuilder;

/// Required upstream artifact keys for impact analysis.
const REQUIRED_UPSTREAM_KEYS: &[&str] = &["dependency_graph"];

/// Optional upstream artifact keys that enrich the analysis.
const OPTIONAL_UPSTREAM_KEYS: &[&str] = &["requirement_traces", "business_rules"];

#[async_trait::async_trait]
impl ContextBuilder for ImpactContextBuilder {
    async fn build_context(&self, input: &Value) -> Result<Value, anyhow::Error> {
        // Validate required upstream artifacts
        for key in REQUIRED_UPSTREAM_KEYS {
            if input.get(*key).is_none() {
                return Err(anyhow::anyhow!(
                    "Missing required upstream artifact: '{}'. \
                     Impact analysis requires at minimum DependencyAnalysis output.",
                    key
                ));
            }
        }

        // Construct context with required and optional artifacts
        let mut context = serde_json::json!({
            "target_change": input.get("target_change_description").cloned().unwrap_or(Value::Null),
            "dependency_graph": input["dependency_graph"],
        });

        // Include optional artifacts if present
        for key in OPTIONAL_UPSTREAM_KEYS {
            if let Some(val) = input.get(*key) {
                context[*key] = val.clone();
            }
        }

        Ok(context)
    }
}
