use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModernizationAssessment {
    pub readiness_score: u16,
    pub blockers: Vec<String>,
    pub recommendations: Vec<String>,
    pub complexity_drivers: Vec<String>,
    pub summary: String,
}
