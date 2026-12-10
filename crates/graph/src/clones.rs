//! Near-duplicate paragraph detection via normalized alphanumeric fingerprints.

use std::collections::HashMap;

use reliq_workspace::{EstateSnapshot, entities_by_kind};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// Normalize paragraph text: uppercase, keep alnum only.
pub fn normalize_paragraph_text(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

fn fingerprint(text: &str) -> String {
    let norm = normalize_paragraph_text(text);
    if norm.len() < 32 {
        return String::new();
    }
    let mut hasher = Sha256::new();
    hasher.update(norm.as_bytes());
    hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn paragraph_body(ent: &reliq_workspace::EstateEntity) -> String {
    ent.properties
        .get("text")
        .or_else(|| ent.properties.get("body"))
        .or_else(|| ent.properties.get("source"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string()
}

/// Find near-duplicate paragraphs across programs by fingerprint.
pub fn analyze_clones(store: &EstateSnapshot) -> Value {
    let mut by_fp: HashMap<String, Vec<Value>> = HashMap::new();

    for ent in entities_by_kind(store, "paragraph") {
        let body = paragraph_body(ent);
        let fp = fingerprint(&body);
        if fp.is_empty() {
            continue;
        }
        let program = ent
            .properties
            .get("program")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        by_fp.entry(fp).or_default().push(json!({
            "name": ent.name,
            "id": ent.id,
            "program": program,
            "source_files": ent.source_files,
        }));
    }

    // Also fingerprint program-level paragraph lists if paragraphs aren't separate entities
    if by_fp.is_empty() {
        for ent in entities_by_kind(store, "program") {
            if let Some(paras) = ent.properties.get("paragraphs").and_then(|v| v.as_array()) {
                for p in paras {
                    let name = p
                        .get("name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("PARA")
                        .to_string();
                    let text = p
                        .get("text")
                        .or_else(|| p.get("body"))
                        .and_then(|v| v.as_str())
                        .unwrap_or(name.as_str());
                    let fp = fingerprint(text);
                    if fp.is_empty() {
                        continue;
                    }
                    by_fp.entry(fp).or_default().push(json!({
                        "name": name,
                        "id": format!("{}:{}", ent.id, name),
                        "program": ent.name,
                        "source_files": ent.source_files,
                    }));
                }
            }
        }
    }

    let mut clones = Vec::new();
    for (fp, members) in by_fp {
        if members.len() < 2 {
            continue;
        }
        let programs: std::collections::HashSet<String> = members
            .iter()
            .filter_map(|m| {
                m.get("program")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
            })
            .collect();
        if programs.len() < 2 && members.len() < 2 {
            continue;
        }
        clones.push(json!({
            "fingerprint": &fp[..16.min(fp.len())],
            "count": members.len(),
            "programs": programs.into_iter().collect::<Vec<_>>(),
            "paragraphs": members,
        }));
    }

    clones.sort_by(|a, b| {
        b["count"]
            .as_u64()
            .unwrap_or(0)
            .cmp(&a["count"].as_u64().unwrap_or(0))
    });
    clones.truncate(100);

    json!({
        "intent": "clone_detection",
        "clones": clones,
        "count": clones.len(),
        "note": "Fingerprints are SHA-256 of alnum-only uppercase paragraph text (min 32 chars).",
    })
}
