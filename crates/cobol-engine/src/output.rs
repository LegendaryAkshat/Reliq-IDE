use serde::{Deserialize, Serialize};

use crate::analyzers::BusinessRule;
use crate::models::{COBOLGraph, CopybookNode, ProgramNode};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessRuleSummary {
    pub rule_id: String,
    pub description: String,
    pub expression: String,
    pub variables: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paragraph: Option<String>,
    #[serde(default = "default_rule_type")]
    pub rule_type: String,
}

fn default_rule_type() -> String {
    "CONDITION".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgramSummary {
    pub program: String,
    pub source_file: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub program_type: Option<String>,
    #[serde(default)]
    pub business_rules: Vec<BusinessRuleSummary>,
}

impl ProgramSummary {
    pub fn from_program(program: &ProgramNode, source_file: &str, rules: &[BusinessRule]) -> Self {
        Self {
            program: program.program_id.clone(),
            source_file: source_file.to_string(),
            program_type: program.program_type.clone(),
            business_rules: rules
                .iter()
                .map(|r| BusinessRuleSummary {
                    rule_id: r.rule_id.clone(),
                    description: r.description.clone(),
                    expression: r.expression.clone(),
                    variables: r.variables.clone(),
                    paragraph: r.paragraph.clone(),
                    rule_type: r.rule_type.clone(),
                })
                .collect(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AnalysisResult {
    pub programs: Vec<ProgramNode>,
    pub copybooks: Vec<CopybookNode>,
    pub summaries: Vec<ProgramSummary>,
    pub graph: COBOLGraph,
    pub errors: Vec<String>,
}
