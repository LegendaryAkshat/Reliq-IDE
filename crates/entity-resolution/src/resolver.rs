use reliq_knowledge::{Confidence, EntityId};
use std::collections::HashMap;
use strsim::normalized_levenshtein;
use thiserror::Error;

use crate::canonicalizer;

#[derive(Debug, Error)]
pub enum ResolutionError {
    #[error("No matching entity found for input: {0}")]
    NoMatchFound(String),
}

#[derive(Debug, Clone)]
pub struct KnownEntity {
    pub id: EntityId,
    pub canonical_name: String,
    pub aliases: Vec<String>,
}

/// Staged Entity Resolution Pipeline.
/// Matches a raw alias string to a list of known canonical entities.
/// Stages:
/// 1. Human Override (highest precedence)
/// 2. Exact Match
/// 3. Normalized / Canonicalized Match
/// 4. Alias Dictionary Match
/// 5. Fuzzy Match (Levenshtein similarity)
pub fn resolve(
    input: &str,
    known_entities: &[KnownEntity],
    human_overrides: &HashMap<String, String>, // key = raw_alias, val = canonical_id
) -> Result<(EntityId, Confidence), ResolutionError> {
    let input_trimmed = input.trim();
    if input_trimmed.is_empty() {
        return Err(ResolutionError::NoMatchFound(input.to_string()));
    }

    // 1. Human Override Match
    if let Some(canonical_id) = human_overrides.get(input_trimmed) {
        let confidence = Confidence::new(
            1.0,
            "HumanOverride",
            format!(
                "Matched via explicit human override mapping: {}",
                input_trimmed
            ),
        );
        return Ok((EntityId::new(canonical_id), confidence));
    }

    // 2. Exact Match against canonical name
    for entity in known_entities {
        if entity.canonical_name.eq_ignore_ascii_case(input_trimmed) {
            let confidence = Confidence::new(
                1.0,
                "ExactMatch",
                format!(
                    "Exact string match against canonical name: {}",
                    entity.canonical_name
                ),
            );
            return Ok((entity.id.clone(), confidence));
        }
    }

    // 3. Normalized/Canonicalized Match
    let input_canonical = canonicalizer::canonicalize(input_trimmed);
    for entity in known_entities {
        let known_canonical = canonicalizer::canonicalize(&entity.canonical_name);
        if input_canonical == known_canonical {
            let confidence = Confidence::new(
                0.95,
                "CanonicalizedMatch",
                format!(
                    "Matched after canonicalizing input '{}' to '{}'",
                    input_trimmed, input_canonical
                ),
            );
            return Ok((entity.id.clone(), confidence));
        }
    }

    // 4. Alias Dictionary Match
    for entity in known_entities {
        for alias in &entity.aliases {
            if alias.eq_ignore_ascii_case(input_trimmed)
                || canonicalizer::canonicalize(alias) == input_canonical
            {
                let confidence = Confidence::new(
                    0.90,
                    "AliasMatch",
                    format!("Matched alias dictionary mapping for: {}", alias),
                );
                return Ok((entity.id.clone(), confidence));
            }
        }
    }

    // 5. Fuzzy Match (similarity threshold >= 0.8)
    let mut best_match: Option<(&KnownEntity, f64)> = None;
    for entity in known_entities {
        let sim = normalized_levenshtein(input_trimmed, &entity.canonical_name);
        if sim >= 0.8 {
            if let Some((_, best_sim)) = best_match {
                if sim > best_sim {
                    best_match = Some((entity, sim));
                }
            } else {
                best_match = Some((entity, sim));
            }
        }
    }

    if let Some((entity, similarity)) = best_match {
        let confidence = Confidence::new(
            similarity as f32,
            "FuzzyMatch",
            format!(
                "Fuzzy matched with Levenshtein similarity of {:.2} against: {}",
                similarity, entity.canonical_name
            ),
        );
        return Ok((entity.id.clone(), confidence));
    }

    Err(ResolutionError::NoMatchFound(input.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resolve_pipeline() {
        let known = vec![
            KnownEntity {
                id: EntityId::new("atm_withdrawal"),
                canonical_name: "ATM Withdrawal".to_string(),
                aliases: vec!["CASH_OUT".to_string()],
            },
            KnownEntity {
                id: EntityId::new("deposit"),
                canonical_name: "Deposit Program".to_string(),
                aliases: vec![],
            },
        ];

        let mut overrides = HashMap::new();
        overrides.insert("DIRTY-INPUT".to_string(), "deposit".to_string());

        // Test human override
        let (id, conf) = resolve("DIRTY-INPUT", &known, &overrides).unwrap();
        assert_eq!(id.0, "deposit");
        assert_eq!(conf.method, "HumanOverride");

        // Test exact match
        let (id, conf) = resolve("ATM Withdrawal", &known, &overrides).unwrap();
        assert_eq!(id.0, "atm_withdrawal");
        assert_eq!(conf.method, "ExactMatch");

        // Test canonicalized match
        let (id, conf) = resolve("atm-withdrawal", &known, &overrides).unwrap();
        assert_eq!(id.0, "atm_withdrawal");
        assert_eq!(conf.method, "CanonicalizedMatch");

        // Test alias match
        let (id, conf) = resolve("CASH_OUT", &known, &overrides).unwrap();
        assert_eq!(id.0, "atm_withdrawal");
        assert_eq!(conf.method, "AliasMatch");

        // Test fuzzy match
        let (id, conf) = resolve("ATM Withdrawl", &known, &overrides).unwrap();
        assert_eq!(id.0, "atm_withdrawal");
        assert_eq!(conf.method, "FuzzyMatch");
        assert!(conf.value >= 0.8);
    }
}
