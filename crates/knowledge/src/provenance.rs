use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ValidationStatus {
    Approved,
    Rejected,
    #[default]
    Pending,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HumanValidation {
    pub validated_by: String,
    pub validated_at: DateTime<Utc>,
    pub status: ValidationStatus,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provenance {
    pub created_by: String,              // User name, agent ID, or parser ID
    pub created_at: DateTime<Utc>,
    pub source_system: String,           // e.g., "git", "jira", "local_fs", "confluence"
    pub source_identifier: String,       // Unique key in source (Jira key, commit SHA, path)
    pub checksum: String,                // SHA-256 integrity hash of original content
    pub method: String,                  // "ast_deterministic", "llm_enriched", "sme_asserted"
    pub parser_version: Option<String>,
    pub llm_model: Option<String>,
    pub prompt_version: Option<String>,
    pub embedding_model: Option<String>,
    pub human_validation: Option<HumanValidation>,
}

impl Provenance {
    pub fn new_system(
        system_name: &str,
        source_system: &str,
        source_identifier: &str,
        checksum: &str,
        method: &str,
    ) -> Self {
        Self {
            created_by: system_name.to_string(),
            created_at: Utc::now(),
            source_system: source_system.to_string(),
            source_identifier: source_identifier.to_string(),
            checksum: checksum.to_string(),
            method: method.to_string(),
            parser_version: None,
            llm_model: None,
            prompt_version: None,
            embedding_model: None,
            human_validation: None,
        }
    }
}
