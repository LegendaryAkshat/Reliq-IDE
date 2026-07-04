use regex::Regex;
use std::sync::LazyLock;

use crate::models::{ProgramNode, VariableNode};

static THRESHOLD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?i)([A-Z][A-Z0-9-]+)\s*(?:>=|<=|>|<|=|NOT\s+EQUAL|EQUAL TO|GREATER\s+THAN|LESS\s+THAN)\s*([A-Z0-9][A-Z0-9-]*|\d[\d.,]*|['"][^'"]*['"])"#,
    )
    .unwrap()
});

#[derive(Debug, Clone)]
pub struct BusinessRule {
    pub rule_id: String,
    pub rule_type: String,
    pub description: String,
    pub expression: String,
    pub variables: Vec<String>,
    pub paragraph: Option<String>,
}

fn classify_condition(cond: &str) -> String {
    let upper = cond.to_uppercase();
    if upper.contains("88") {
        return "STATUS_CHECK".to_string();
    }
    if Regex::new(r"(?i)\b(>=|<=|>|<|GREATER|LESS)\b")
        .unwrap()
        .is_match(cond)
    {
        return "THRESHOLD".to_string();
    }
    if Regex::new(r"(?i)\b(EQUAL|=)\b").unwrap().is_match(cond) {
        return "STATUS_CHECK".to_string();
    }
    "CONDITION".to_string()
}

fn describe_if(cond: &str, paragraph: Option<&str>) -> String {
    let ctx = paragraph.map(|p| format!(" in {p}")).unwrap_or_default();
    format!(
        "Business condition{ctx}: {}",
        &cond.chars().take(80).collect::<String>()
    )
}

fn describe_evaluate(subject: &str, when: &str) -> String {
    format!(
        "Evaluate {} when {}",
        &subject.chars().take(40).collect::<String>(),
        &when.chars().take(40).collect::<String>()
    )
}

fn collect_88_levels(var: &VariableNode) -> Vec<&VariableNode> {
    let mut result = Vec::new();
    if !var.conditions.is_empty() {
        result.push(var);
    }
    for child in &var.children {
        result.extend(collect_88_levels(child));
    }
    result
}

pub fn extract_business_rules(program: &ProgramNode) -> Vec<BusinessRule> {
    let mut rules = Vec::new();
    let pid = &program.program_id;
    let mut seq = 0u32;

    let mut rid = || {
        seq += 1;
        format!("RULE:{pid}:{seq:04}")
    };

    let all_vars: Vec<&VariableNode> = program
        .working_storage
        .iter()
        .chain(program.linkage_section.iter())
        .collect();

    for var in all_vars {
        for parent_var in collect_88_levels(var) {
            for cond in &parent_var.conditions {
                let parent_name = cond
                    .parent_variable
                    .clone()
                    .unwrap_or_else(|| parent_var.name.clone());
                let expr = format!("{parent_name} = {}", cond.values.join(", "));
                rules.push(BusinessRule {
                    rule_id: rid(),
                    rule_type: "88_LEVEL".to_string(),
                    description: format!("Condition {}: {expr}", cond.name),
                    expression: expr,
                    variables: if parent_name.is_empty() {
                        vec![]
                    } else {
                        vec![parent_name]
                    },
                    paragraph: None,
                });
            }
        }
    }

    for para in &program.paragraphs {
        for ifs in &para.if_statements {
            let cond = &ifs.condition;
            let rule_type = classify_condition(cond);
            rules.push(BusinessRule {
                rule_id: rid(),
                rule_type,
                description: describe_if(cond, Some(&para.name)),
                expression: cond.clone(),
                variables: ifs.condition_variables.clone(),
                paragraph: Some(para.name.clone()),
            });

            for cap in THRESHOLD.captures_iter(cond) {
                let lhs = cap
                    .get(1)
                    .map(|m| m.as_str().to_uppercase())
                    .unwrap_or_default();
                let rhs = cap
                    .get(2)
                    .map(|m| m.as_str().to_string())
                    .unwrap_or_default();
                rules.push(BusinessRule {
                    rule_id: rid(),
                    rule_type: "THRESHOLD".to_string(),
                    description: format!("Threshold check: {lhs} vs {rhs}"),
                    expression: cap
                        .get(0)
                        .map(|m| m.as_str().to_string())
                        .unwrap_or_default(),
                    variables: vec![lhs],
                    paragraph: Some(para.name.clone()),
                });
            }
        }

        for evs in &para.evaluate_statements {
            for wc in &evs.when_clauses {
                rules.push(BusinessRule {
                    rule_id: rid(),
                    rule_type: "CONDITION".to_string(),
                    description: describe_evaluate(&evs.subject, wc),
                    expression: format!("EVALUATE {} WHEN {wc}", evs.subject),
                    variables: evs.subject_variables.clone(),
                    paragraph: Some(para.name.clone()),
                });
            }
        }
    }

    rules
}
