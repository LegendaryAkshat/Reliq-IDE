//! Post-generation verification: LLM claims must resolve to estate evidence.

use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;
use reliq_workspace::EstateSnapshot;
use serde::{Deserialize, Serialize};

use crate::retrieval::{AnswerBlock, RetrievalHit};

static PROGRAM_TOKEN_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b([A-Z][A-Z0-9]{2,}(?:-[A-Z0-9]+)*)\b").unwrap());

static FILE_LINE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b([\w./\\-]+\.(?:cbl|cob|cpy|jcl|prc|sql))(?::(\d+))?\b").unwrap()
});

static CALLS_CLAIM_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b([A-Z][A-Z0-9-]{2,})\b(?:\s+(?:calls?|invokes?|executes?|links?\s+to)\s+|\s*→\s*|\s*->\s*)\b([A-Z][A-Z0-9-]{2,})\b")
        .unwrap()
});

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnverifiableClaim {
    pub claim: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerifiedAnswer {
    pub answer: String,
    pub unverifiable_claims: Vec<UnverifiableClaim>,
    pub verified_citations: Vec<String>,
}

/// Collect citation strings known from retrieval / answer blocks.
pub fn known_citations(blocks: &[AnswerBlock], hits: &[RetrievalHit]) -> HashSet<String> {
    let mut set = HashSet::new();
    for b in blocks {
        set.insert(b.program.to_uppercase());
        for e in &b.evidences {
            if !e.citation.is_empty() {
                set.insert(e.citation.clone());
                set.insert(normalize_cite(&e.citation));
            }
        }
    }
    for h in hits {
        if !h.citation.is_empty() {
            set.insert(h.citation.clone());
            set.insert(normalize_cite(&h.citation));
        }
        if !h.label.is_empty() {
            set.insert(h.label.to_uppercase());
        }
        set.insert(h.id.clone());
    }
    set
}

fn normalize_cite(s: &str) -> String {
    s.replace('\\', "/").to_lowercase()
}

/// Verify an LLM answer against estate entities and retrieved evidence.
/// Returns a possibly annotated answer plus unverifiable claims.
pub fn verify_answer(
    answer: &str,
    store: &EstateSnapshot,
    blocks: &[AnswerBlock],
    hits: &[RetrievalHit],
) -> VerifiedAnswer {
    let citations = known_citations(blocks, hits);
    let entity_names: HashSet<String> = store
        .entities
        .values()
        .map(|e| e.name.to_uppercase())
        .collect();
    let edge_pairs: HashSet<(String, String, String)> = store
        .edges
        .iter()
        .filter_map(|e| {
            let from = store.entities.get(&e.from_id)?;
            let to = store.entities.get(&e.to_id)?;
            Some((
                from.name.to_uppercase(),
                to.name.to_uppercase(),
                e.rel_type.to_uppercase(),
            ))
        })
        .collect();

    let mut unverifiable = Vec::new();
    let mut verified = Vec::new();

    for cap in FILE_LINE_RE.captures_iter(answer) {
        let path = cap.get(1).map(|m| m.as_str()).unwrap_or("");
        let norm = normalize_cite(path);
        let known = citations
            .iter()
            .any(|c| normalize_cite(c).contains(&norm) || norm.contains(&normalize_cite(c)));
        let in_files = store
            .files
            .keys()
            .any(|p| normalize_cite(p).contains(&norm));
        if known || in_files {
            verified.push(
                cap.get(0)
                    .map(|m| m.as_str().to_string())
                    .unwrap_or_default(),
            );
        } else {
            unverifiable.push(UnverifiableClaim {
                claim: cap
                    .get(0)
                    .map(|m| m.as_str().to_string())
                    .unwrap_or_default(),
                reason: "Cited file path not found in retrieved evidence or estate files".into(),
            });
        }
    }

    for cap in CALLS_CLAIM_RE.captures_iter(answer) {
        let from = cap
            .get(1)
            .map(|m| m.as_str().to_uppercase())
            .unwrap_or_default();
        let to = cap
            .get(2)
            .map(|m| m.as_str().to_uppercase())
            .unwrap_or_default();
        let stop = [
            "THE", "AND", "FOR", "WITH", "FROM", "THIS", "THAT", "WHEN", "THEN", "ELSE",
        ];
        if stop.contains(&from.as_str()) || stop.contains(&to.as_str()) {
            continue;
        }
        let has_edge = edge_pairs.iter().any(|(f, t, rel)| {
            f == &from
                && t == &to
                && matches!(
                    rel.as_str(),
                    "CALLS" | "EXECUTES" | "INVOKES" | "PERFORMS" | "CICS" | "USES_COPYBOOK"
                )
        });
        let both_in_evidence = citations.contains(&from) && citations.contains(&to);
        if has_edge || both_in_evidence {
            verified.push(format!("{from} → {to}"));
        } else if entity_names.contains(&from) || entity_names.contains(&to) {
            unverifiable.push(UnverifiableClaim {
                claim: format!("{from} calls/executes {to}"),
                reason: "No matching CALLS/EXECUTES/USES edge found in estate graph".into(),
            });
        }
    }

    // Flag program tokens mentioned that are neither in estate nor evidence
    for cap in PROGRAM_TOKEN_RE.captures_iter(answer) {
        let tok = cap
            .get(1)
            .map(|m| m.as_str().to_uppercase())
            .unwrap_or_default();
        let stop = [
            "COBOL",
            "JCL",
            "DB2",
            "CICS",
            "IMS",
            "VSAM",
            "EXEC",
            "PROC",
            "COPY",
            "CALL",
            "PERFORM",
            "PROGRAM",
            "TABLE",
            "FILE",
            "JOB",
            "STEP",
            "DD",
            "DSN",
            "SQL",
            "SELECT",
            "INSERT",
            "UPDATE",
            "DELETE",
            "FROM",
            "WHERE",
            "THEN",
            "ELSE",
            "WHEN",
            "END",
            "DIVISION",
            "SECTION",
            "WORKING",
            "STORAGE",
            "LINKAGE",
            "PROCEDURE",
            "IDENTIFICATION",
            "ENVIRONMENT",
            "DATA",
            "RELIQ",
            "BASED",
            "ADDITIONAL",
            "CONTEXT",
            "NONE",
            "TRUE",
            "FALSE",
            "NULL",
        ];
        if stop.contains(&tok.as_str()) || tok.len() < 4 {
            continue;
        }
        if entity_names.contains(&tok) || citations.contains(&tok) {
            verified.push(tok);
            continue;
        }
        // Only flag if it looks like a program id (alphanumeric, often ends with digit or has hyphen)
        if tok.chars().any(|c| c.is_ascii_digit()) || tok.contains('-') {
            unverifiable.push(UnverifiableClaim {
                claim: tok,
                reason: "Named artifact not present in estate or retrieved evidence".into(),
            });
        }
    }

    // Dedup unverifiable by claim text
    let mut seen = HashSet::new();
    unverifiable.retain(|u| seen.insert(u.claim.clone()));
    verified.sort();
    verified.dedup();

    let mut annotated = answer.to_string();
    if !unverifiable.is_empty() {
        annotated.push_str("\n\n---\nUnverified claims (no estate evidence):\n");
        for u in &unverifiable {
            annotated.push_str(&format!("• {} — {}\n", u.claim, u.reason));
        }
    }

    VerifiedAnswer {
        answer: annotated,
        unverifiable_claims: unverifiable,
        verified_citations: verified,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use reliq_workspace::{DependencyEdge, EstateEntity, EstateSnapshot};
    use std::collections::HashMap;
    use std::path::Path;

    fn sample_store() -> EstateSnapshot {
        let mut store = EstateSnapshot::empty(Path::new("/tmp/estate"));
        store.entities.insert(
            "program:PROGAB".into(),
            EstateEntity {
                id: "program:PROGAB".into(),
                kind: "program".into(),
                name: "PROGAB".into(),
                properties: HashMap::new(),
                source_files: vec!["progab.cbl".into()],
                line_count: 10,
            },
        );
        store.entities.insert(
            "program:PROGBC".into(),
            EstateEntity {
                id: "program:PROGBC".into(),
                kind: "program".into(),
                name: "PROGBC".into(),
                properties: HashMap::new(),
                source_files: vec!["progbc.cbl".into()],
                line_count: 10,
            },
        );
        let mut edge = DependencyEdge::new(
            "program:PROGAB",
            "program:PROGBC",
            "CALLS",
            Path::new("progab.cbl"),
        );
        edge.line = Some(42);
        store.edges.push(edge);
        store
    }

    #[test]
    fn verifies_real_call_edge() {
        let store = sample_store();
        let result = verify_answer("PROGAB calls PROGBC at progab.cbl:42", &store, &[], &[]);
        assert!(
            result
                .unverifiable_claims
                .iter()
                .all(|c| !c.claim.contains("PROGAB calls")),
            "{:?}",
            result.unverifiable_claims
        );
    }

    #[test]
    fn flags_invented_call() {
        let store = sample_store();
        let result = verify_answer("PROGAB calls FAKEXYZ99", &store, &[], &[]);
        assert!(
            result
                .unverifiable_claims
                .iter()
                .any(|c| c.claim.contains("FAKEXYZ") || c.claim.contains("calls")),
            "{:?}",
            result.unverifiable_claims
        );
    }
}
