//! Structured estate overview for broad meta questions.

use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;
use reliq_workspace::{EstateQueryEngine, EstateSnapshot, WorkspaceResponse, dependents_of};
use serde_json::json;

use crate::retrieval::{RagMode, RetrievalBundle, RetrievalHit};

static OVERVIEW_INTENT_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?is)(?:\b(tell\s+me\s+about|what\s+is|describe|summarize|summary\s+of|overview\s+of)\b.*\b(project|codebase|estate|workspace|application)\b)|(?:\b(project|codebase|estate)\s+overview\b)|(?:\bwhat\s+does\s+this\s+(project|codebase|application)\b)",
    )
    .unwrap()
});

#[derive(Debug, Clone)]
pub struct ProjectOverview {
    pub project_name: String,
    pub blurb: Option<String>,
    pub programs: u64,
    pub copybooks: u64,
    pub jcl_jobs: u64,
    pub tables: u64,
    pub entities: u64,
    pub edges: u64,
    pub entry_point_count: u64,
    pub top_programs: Vec<(String, usize, String)>,
    pub entry_points: Vec<String>,
    pub extensions: Vec<(String, usize)>,
}

pub fn is_overview_query(question: &str) -> bool {
    OVERVIEW_INTENT_RE.is_match(question.trim())
}

fn json_u64(v: &serde_json::Value) -> u64 {
    v.as_u64()
        .or_else(|| v.as_i64().map(|n| n.max(0) as u64))
        .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
        .unwrap_or(0)
}

fn project_name_from(root: &Path, workspace: Option<&WorkspaceResponse>) -> String {
    if let Some(ws) = workspace {
        let base = Path::new(&ws.root_path)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("Project");
        return base.to_string();
    }
    root.file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("Project")
        .to_string()
}

fn carddemo_blurb(root: &Path) -> Option<String> {
    let lower = root.to_string_lossy().to_lowercase();
    if lower.contains("carddemo") {
        Some(
            "AWS CardDemo — sample mainframe credit-card application with COBOL, JCL, DB2, CICS, and IMS modules."
                .into(),
        )
    } else {
        None
    }
}

pub fn program_purpose_hint(name: &str) -> String {
    let upper = name.to_uppercase();
    if upper.contains("CBACT") {
        return "card account maintenance".into();
    }
    if upper.contains("CBTRN") {
        return "card transaction processing".into();
    }
    if upper.contains("COCRD") || upper.contains("CARD") {
        return "card program logic".into();
    }
    if upper.contains("CBINT") {
        return "interest calculation".into();
    }
    if upper.contains("PAY") {
        return "payment batch processing".into();
    }
    "enterprise program".into()
}

pub fn build_project_overview(
    store: &EstateSnapshot,
    root: &Path,
    workspace: Option<&WorkspaceResponse>,
) -> RetrievalBundle {
    let qe = EstateQueryEngine::new(store);
    let inv = qe.inventory_summary();

    let programs = json_u64(inv.get("programs").unwrap_or(&json!(0)));
    let copybooks = json_u64(inv.get("copybooks").unwrap_or(&json!(0)));
    let jcl_jobs = json_u64(inv.get("jcl_jobs").unwrap_or(&json!(0)));
    let tables = json_u64(inv.get("tables").unwrap_or(&json!(0)));
    let entities = json_u64(inv.get("total_entities").unwrap_or(&json!(0)));
    let edges = json_u64(inv.get("total_dependencies").unwrap_or(&json!(0)));
    let entry_point_count = json_u64(inv.get("entry_points").unwrap_or(&json!(0)));

    let mut top_programs: Vec<(String, usize, String)> = store
        .entities
        .values()
        .filter(|e| e.kind == "program")
        .map(|e| {
            let fan_in = dependents_of(store, &e.id).len();
            (e.name.clone(), fan_in, program_purpose_hint(&e.name))
        })
        .collect();
    top_programs.sort_by(|a, b| b.1.cmp(&a.1));
    top_programs.truncate(5);

    let entry_points: Vec<String> = qe.entry_points().into_iter().take(5).collect();

    let extensions: Vec<(String, usize)> = workspace
        .map(|ws| {
            let mut exts: Vec<(String, usize)> = ws
                .extensions
                .iter()
                .map(|e| (e.ext.clone(), e.count))
                .collect();
            exts.sort_by(|a, b| b.1.cmp(&a.1));
            exts.truncate(5);
            exts
        })
        .unwrap_or_default();

    let overview = ProjectOverview {
        project_name: project_name_from(root, workspace),
        blurb: carddemo_blurb(root),
        programs,
        copybooks,
        jcl_jobs,
        tables,
        entities,
        edges,
        entry_point_count,
        top_programs: top_programs.clone(),
        entry_points: entry_points.clone(),
        extensions,
    };

    let mut hits = vec![RetrievalHit {
        id: "estate:overview".into(),
        label: "Project overview".into(),
        kind: "estate".into(),
        detail: format!(
            "{} programs · {} copybooks · {} JCL jobs · {} tables · {} entities · {} edges",
            overview.programs,
            overview.copybooks,
            overview.jcl_jobs,
            overview.tables,
            overview.entities,
            overview.edges
        ),
        citation: root.to_string_lossy().to_string(),
        score: 1.0,
        source_type: "estate".into(),
    }];

    for (name, fan_in, purpose) in &top_programs {
        hits.push(RetrievalHit {
            id: format!("estate:program:{name}"),
            label: name.clone(),
            kind: "program".into(),
            detail: format!("fan-in {fan_in} — {purpose}"),
            citation: String::new(),
            score: 0.9,
            source_type: "estate".into(),
        });
    }

    let context_block = format_overview_context(&overview);

    RetrievalBundle {
        hits,
        mode: RagMode::Graph,
        context_block,
        overview: Some(overview),
    }
}

fn format_overview_context(overview: &ProjectOverview) -> String {
    let mut lines = vec![format!("## Project overview: {}", overview.project_name)];
    if let Some(blurb) = &overview.blurb {
        lines.push(blurb.clone());
    }
    lines.push(format!(
        "Scope: {} programs, {} copybooks, {} JCL jobs, {} tables",
        overview.programs, overview.copybooks, overview.jcl_jobs, overview.tables
    ));
    lines.push(format!(
        "Indexed: {} entities, {} dependency edges, {} entry points",
        overview.entities, overview.edges, overview.entry_point_count
    ));
    if !overview.top_programs.is_empty() {
        lines.push("Top programs by fan-in:".into());
        for (name, fan_in, purpose) in &overview.top_programs {
            lines.push(format!("- {name} (fan-in {fan_in}) — {purpose}"));
        }
    }
    if !overview.entry_points.is_empty() {
        lines.push(format!(
            "Entry points: {}",
            overview.entry_points.join(", ")
        ));
    }
    lines.join("\n")
}

pub fn format_overview_answer(bundle: &RetrievalBundle, _question: &str) -> String {
    let Some(overview) = bundle.overview.as_ref() else {
        return String::new();
    };

    let mut lines = vec![format!(
        "Project overview — {} (graph RAG)",
        overview.project_name
    )];

    if let Some(blurb) = &overview.blurb {
        lines.push(blurb.clone());
    }

    lines.push(format!(
        "Scope: {} programs · {} copybooks · {} JCL jobs · {} tables",
        overview.programs, overview.copybooks, overview.jcl_jobs, overview.tables
    ));
    lines.push(format!(
        "Indexed: {} entities · {} dependency edges · {} entry points",
        overview.entities, overview.edges, overview.entry_point_count
    ));

    if !overview.extensions.is_empty() {
        let ext_summary: Vec<String> = overview
            .extensions
            .iter()
            .map(|(ext, count)| format!("{ext} ({count})"))
            .collect();
        lines.push(format!("File types: {}", ext_summary.join(", ")));
    }

    if !overview.top_programs.is_empty() {
        lines.push(String::new());
        lines.push("Top programs by fan-in:".into());
        for (name, fan_in, purpose) in &overview.top_programs {
            lines.push(format!("- {name} (fan-in {fan_in}) — {purpose}"));
        }
    }

    if !overview.entry_points.is_empty() {
        lines.push(String::new());
        lines.push(format!(
            "Entry points: {}",
            overview.entry_points.join(", ")
        ));
    }

    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use reliq_workspace::entity_id;
    use std::collections::HashMap;

    fn sample_store() -> EstateSnapshot {
        let mut store = EstateSnapshot::empty(Path::new("/tmp/carddemo"));
        store.stats.insert("entity_count".into(), json!(42));
        store.stats.insert("edge_count".into(), json!(100));
        store.stats.insert("entry_point_count".into(), json!(3));
        store.entities.insert(
            entity_id("program", "CBACT01C"),
            reliq_workspace::EstateEntity {
                id: entity_id("program", "CBACT01C"),
                kind: "program".into(),
                name: "CBACT01C".into(),
                properties: HashMap::new(),
                source_files: vec!["app/cbl/CBACT01C.cbl".into()],
                line_count: 100,
            },
        );
        store
    }

    #[test]
    fn overview_intent_detected() {
        assert!(is_overview_query("tell me about this project"));
        assert!(is_overview_query("What is this codebase?"));
        assert!(is_overview_query("project overview"));
    }

    #[test]
    fn domain_query_not_overview() {
        assert!(!is_overview_query(
            "Which programs implement interest calculation?"
        ));
    }

    #[test]
    fn overview_builder_includes_counts() {
        let store = sample_store();
        let bundle = build_project_overview(&store, Path::new("/tmp/carddemo"), None);
        assert!(bundle.overview.is_some());
        let ov = bundle.overview.as_ref().unwrap();
        assert_eq!(ov.programs, 1);
        assert!(!bundle.hits.is_empty());
        let answer = format_overview_answer(&bundle, "tell me about this project");
        assert!(answer.contains("Project overview"));
        assert!(answer.contains("programs"));
    }
}
