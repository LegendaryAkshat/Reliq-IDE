//! Blueprint scoring formulas — entry, business logic, impact, confidence.

use std::collections::HashSet;

use regex::Regex;
use reliq_workspace::{EstateEntity, EstateSnapshot, dependencies_of, dependents_of};
use std::sync::LazyLock;

pub static ARITHMETIC_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b(COMPUTE|ADD|SUBTRACT|MULTIPLY|DIVIDE)\b").unwrap());
pub static INTEREST_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(interest|accrual|rate|apr|mortgage|premium|fee|balance|tax|eligib)\w*\b")
        .unwrap()
});

pub fn compute_confidence(
    source_evidence: f64,
    graph_evidence: f64,
    lexical_evidence: f64,
    semantic_evidence: f64,
) -> f64 {
    (0.4 * source_evidence
        + 0.3 * graph_evidence
        + 0.2 * lexical_evidence
        + 0.1 * semantic_evidence)
        .min(1.0)
}

pub fn entry_score(
    store: &EstateSnapshot,
    program_id: &str,
    jcl_roots: &HashSet<String>,
) -> (f64, Vec<String>) {
    let Some(ent) = store.entities.get(program_id) else {
        return (0.0, vec![]);
    };

    let pname = ent.name.to_uppercase();
    let mut reasons = Vec::new();
    let mut score = 0.0;

    let jcl_signal = if jcl_roots.contains(&pname)
        || ent
            .properties
            .get("jcl_root")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    {
        1.0
    } else {
        0.0
    };
    if jcl_signal > 0.0 {
        score += 5.0 * jcl_signal;
        reasons.push("Referenced by JCL EXEC PGM=".into());
    }

    let inbound_calls: Vec<_> = dependents_of(store, program_id)
        .into_iter()
        .filter(|e| matches!(e.rel_type.as_str(), "CALLS" | "EXECUTES" | "INVOKES"))
        .collect();
    if inbound_calls.is_empty() {
        score += 3.0;
        reasons.push("No incoming CALL edges".into());
    }

    let outbound = dependencies_of(store, program_id);
    let fanout = (outbound.len() as f64 / 10.0).min(1.0);
    if fanout > 0.2 {
        score += 2.0 * fanout;
        reasons.push(format!("Downstream fan-out ({} links)", outbound.len()));
    }

    if ent
        .properties
        .get("reads_primary_input")
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
    {
        score += 2.0;
        reasons.push("Reads primary input dataset early".into());
    }

    let prog_type = ent
        .properties
        .get("program_type")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_uppercase();
    if ent
        .properties
        .get("is_entry_point")
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
        || prog_type.contains("CICS")
    {
        score += 1.0;
        reasons.push("Transaction / CICS entry signal".into());
    }

    let centrality =
        (dependents_of(store, program_id).len() + outbound.len()).min(20) as f64 / 20.0;
    score += 1.0 * centrality;
    if centrality > 0.3 {
        reasons.push("High graph centrality".into());
    }

    ((score * 100.0).round() / 100.0, reasons)
}

pub fn business_logic_score(
    query: &str,
    text: &str,
    fields: &[String],
    rule_confidence: f64,
    semantic_similarity: f64,
    job_execution: f64,
    paragraph_importance: f64,
    dependency_centrality: f64,
) -> f64 {
    let q_tokens: HashSet<String> = Regex::new(r"[a-z0-9]+")
        .unwrap()
        .find_iter(&query.to_lowercase())
        .map(|m| m.as_str().to_string())
        .collect();
    let t_tokens: HashSet<String> = Regex::new(r"[a-z0-9]+")
        .unwrap()
        .find_iter(&text.to_lowercase())
        .map(|m| m.as_str().to_string())
        .collect();
    let lexical = if q_tokens.is_empty() {
        0.0
    } else {
        q_tokens.intersection(&t_tokens).count() as f64 / q_tokens.len() as f64
    };

    let field_overlap = if fields.is_empty() {
        0.0
    } else {
        let hits = fields
            .iter()
            .filter(|f| {
                let fl = f.to_lowercase();
                q_tokens.iter().any(|t| fl.contains(t))
            })
            .count();
        hits as f64 / fields.len() as f64
    };

    let arithmetic = if ARITHMETIC_RE.is_match(text) {
        1.0
    } else {
        0.0
    };
    let domain_boost = if INTEREST_RE.is_match(query) && INTEREST_RE.is_match(text) {
        1.0
    } else {
        0.0
    };

    let score = 3.0 * semantic_similarity
        + 2.0 * lexical
        + 2.0 * field_overlap
        + 2.0 * arithmetic * (0.5 + 0.5 * domain_boost)
        + 1.5 * dependency_centrality
        + 1.0 * job_execution
        + 1.0 * paragraph_importance
        + 2.0 * rule_confidence;

    (score * 1000.0).round() / 1000.0
}

pub fn impact_score(
    direct_usage: f64,
    downstream_programs: usize,
    job_count: usize,
    rule_count: usize,
    report_count: usize,
    transaction_count: usize,
) -> f64 {
    let score = 4.0 * direct_usage.min(1.0)
        + 3.0 * (downstream_programs as f64 / 10.0).min(1.0)
        + 2.0 * (job_count as f64 / 5.0).min(1.0)
        + 2.0 * (rule_count as f64 / 10.0).min(1.0)
        + 1.5 * (report_count as f64 / 5.0).min(1.0)
        + 1.0 * (transaction_count as f64 / 5.0).min(1.0);
    (score.min(10.0) / 10.0 * 1000.0).round() / 1000.0
}

pub fn confidence_label(value: f64) -> &'static str {
    if value >= 0.9 {
        "confirmed"
    } else if value >= 0.75 {
        "high"
    } else if value >= 0.5 {
        "medium"
    } else {
        "low"
    }
}

pub fn business_score(
    query: &str,
    program: &str,
    paragraph: Option<&str>,
    expression: &str,
    variables: &[String],
    semantic_similarity: f64,
    rule_confidence: f64,
    job_execution: f64,
    paragraph_importance: f64,
    dependency_centrality: f64,
) -> f64 {
    let text = format!("{} {} {}", program, paragraph.unwrap_or(""), expression);
    business_logic_score(
        query,
        &text,
        variables,
        rule_confidence,
        semantic_similarity,
        job_execution,
        paragraph_importance,
        dependency_centrality,
    )
}

pub fn simple_semantic_similarity(query: &str, text: &str) -> f64 {
    let synonyms: [(&str, &[&str]); 5] = [
        (
            "interest",
            &["interest", "accrual", "apr", "rate", "finance"],
        ),
        (
            "calculate",
            &["calculate", "compute", "calc", "derive", "determine"],
        ),
        ("fee", &["fee", "charge", "premium", "cost"]),
        ("validate", &["validate", "check", "verify", "eligibility"]),
        ("mortgage", &["mortgage", "loan", "principal"]),
    ];

    let q_words: Vec<String> = Regex::new(r"[a-z]+")
        .unwrap()
        .find_iter(&query.to_lowercase())
        .map(|m| m.as_str().to_string())
        .collect();
    let mut expanded: HashSet<String> = q_words.iter().cloned().collect();
    for w in &q_words {
        for (key, group) in synonyms {
            if group.contains(&w.as_str()) || w.as_str() == key {
                expanded.extend(group.iter().map(|s| s.to_string()));
            }
        }
    }
    let t_words: HashSet<String> = Regex::new(r"[a-z0-9]+")
        .unwrap()
        .find_iter(&text.to_lowercase())
        .map(|m| m.as_str().to_string())
        .collect();
    if expanded.is_empty() {
        return 0.0;
    }
    expanded.intersection(&t_words).count() as f64 / expanded.len() as f64
}

pub fn entity_ai_confidence(ent: &EstateEntity, fan_in: usize, fan_out: usize) -> i64 {
    let source_evidence = if ent.source_files.is_empty() {
        0.3
    } else {
        1.0
    };
    let graph_evidence = ((fan_in + fan_out) as f64 / 20.0).min(1.0);
    let lexical_evidence = if ent.properties.contains_key("business_purpose") {
        1.0
    } else {
        0.5
    };
    let semantic_evidence = if ent.properties.contains_key("semantic_ir")
        || ent.properties.contains_key("business_rules")
    {
        0.85
    } else {
        0.7
    };
    let conf = compute_confidence(
        source_evidence,
        graph_evidence,
        lexical_evidence,
        semantic_evidence,
    );
    (conf * 100.0).round() as i64
}

pub fn technical_summary(
    ent: &EstateEntity,
    kind: &str,
    name: &str,
    fan_in: usize,
    fan_out: usize,
    store: &EstateSnapshot,
    eid: &str,
) -> String {
    let source_count = ent.source_files.len();
    let deps = dependencies_of(store, eid);
    let mut kind_counts: std::collections::HashMap<String, usize> =
        std::collections::HashMap::new();
    for edge in deps {
        let dep_kind = store
            .entities
            .get(&edge.to_id)
            .map(|e| e.kind.as_str())
            .unwrap_or("unknown");
        *kind_counts.entry(dep_kind.to_string()).or_default() += 1;
    }
    let mut top_kinds: Vec<_> = kind_counts.into_iter().collect();
    top_kinds.sort_by(|a, b| b.1.cmp(&a.1));
    let kinds_str = if top_kinds.is_empty() {
        "none".to_string()
    } else {
        top_kinds
            .iter()
            .take(3)
            .map(|(k, c)| format!("{k} ({c})"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    format!(
        "{name} is a {kind} with {source_count} source file(s). \
         Graph: {fan_in} inbound, {fan_out} outbound. Top outbound kinds: {kinds_str}."
    )
}
