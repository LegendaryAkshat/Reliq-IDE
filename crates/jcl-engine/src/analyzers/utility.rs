//! Phase 14 — Utility recognition.

use crate::models::ast::StepNode;
use std::collections::HashMap;
use std::sync::LazyLock;

static UTILITIES: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| {
    let mut m = HashMap::new();
    for (k, v) in [
        ("IEBGENER", "IEBGENER"),
        ("IEBCOPY", "IEBCOPY"),
        ("IEBPTPCH", "IEBPTPCH"),
        ("IEBUPDTE", "IEBUPDTE"),
        ("IEBISAM", "IEBISAM"),
        ("IEFBR14", "IEFBR14"),
        ("IDCAMS", "IDCAMS"),
        ("SORT", "SORT"),
        ("ICETOOL", "DFSORT"),
        ("IKJEFT01", "TSO"),
        ("IKJEFT1A", "TSO"),
        ("HEWL", "LINKEDIT"),
        ("IEWL", "LINKEDIT"),
        ("AMASPZAP", "AMASPZAP"),
        ("ADRDSSU", "ADRDSSU"),
        ("DITTO", "DITTO"),
        ("DFSRRC00", "IMS"),
    ] {
        m.insert(k, v);
    }
    m
});

pub fn detect_utility(step: &StepNode) -> Option<String> {
    let pgm = step.exec_node.pgm.as_deref().unwrap_or("").to_uppercase();
    UTILITIES.get(pgm.as_str()).map(|s| s.to_string())
}
