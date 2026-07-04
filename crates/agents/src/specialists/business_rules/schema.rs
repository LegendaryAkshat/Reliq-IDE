use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessRule {
    pub rule_id: String,
    pub description: String,
    pub condition: String,
    pub action: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessRuleExtraction {
    pub rules: Vec<BusinessRule>,
    pub assumptions: Vec<String>,
    pub confidence: u16,
    pub evidence: Vec<String>,
}
