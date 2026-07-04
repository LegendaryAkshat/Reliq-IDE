use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Confidence {
    pub value: f32,                  // Value between 0.0 and 1.0
    pub method: String,              // Method used (e.g., "ExactMatch", "FuzzyMatch")
    pub evidence_count: usize,       // Number of reinforcing sources
    pub explanation: String,         // Explanatory explanation for developer UI
}

impl Confidence {
    pub fn new(value: f32, method: impl Into<String>, explanation: impl Into<String>) -> Self {
        Self {
            value: value.clamp(0.0, 1.0),
            method: method.into(),
            evidence_count: 1,
            explanation: explanation.into(),
        }
    }

    pub fn deterministic() -> Self {
        Self {
            value: 1.0,
            method: "Deterministic".to_string(),
            evidence_count: 1,
            explanation: "Deterministic matching rule applied.".to_string(),
        }
    }

    pub fn low(explanation: impl Into<String>) -> Self {
        Self {
            value: 0.2,
            method: "LowConfidence".to_string(),
            evidence_count: 0,
            explanation: explanation.into(),
        }
    }
}
