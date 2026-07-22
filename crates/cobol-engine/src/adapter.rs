use std::collections::HashMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::engine::COBOLAnalysisEngine;
use crate::models::{CopybookNode, GraphEdge, GraphNode};

const PARSER_CONFIDENCE: f64 = 1.0;
const INFERRED_CONFIDENCE: f64 = 0.85;

fn entity_id(kind: &str, name: &str) -> String {
    format!("{}:{}", kind.to_lowercase(), name.trim().to_uppercase())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EstateEntity {
    pub id: String,
    pub kind: String,
    pub name: String,
    pub properties: HashMap<String, serde_json::Value>,
    pub source_files: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencyEdge {
    pub from_id: String,
    pub to_id: String,
    pub rel_type: String,
    pub source_file: String,
    pub line: Option<usize>,
    pub properties: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AdapterArtifacts {
    pub source_file: String,
    pub extension: String,
    pub engine: String,
    pub line_count: usize,
    pub byte_size: usize,
    pub entities: Vec<EstateEntity>,
    pub edges: Vec<DependencyEdge>,
    pub is_entry_point: bool,
    pub errors: Vec<String>,
    #[serde(default)]
    pub parse_warnings: Vec<String>,
}

fn node_kind(node_type: &str) -> Option<&'static str> {
    match node_type {
        "Program" => Some("program"),
        "Copybook" => Some("copybook"),
        "Db2Table" => Some("table"),
        "File" => Some("file"),
        "CicsResource" => Some("cics_resource"),
        "BmsMap" => Some("cics_map"),
        "CalledProgram" => Some("called_program"),
        "SqlInclude" => Some("sql_include"),
        "ImsSegment" => Some("ims_segment"),
        "Paragraph" => Some("paragraph"),
        "Variable" => Some("variable"),
        "Section" => Some("section"),
        "BusinessRule" => Some("business_rule"),
        _ => None,
    }
}

fn map_relationship(rel: &str) -> &str {
    match rel {
        "USES_COPYBOOK" | "COPY" => "USES_COPYBOOK",
        "CALLS" => "CALLS",
        "PERFORMS" => "PERFORMS",
        "GOTO" => "GO_TO",
        "READS_TABLE" => "READS_TABLE",
        "WRITES_TABLE" => "WRITES_TABLE",
        "UPDATES_TABLE" => "UPDATES_TABLE",
        "DELETES_TABLE" => "DELETES_TABLE",
        "READS_FILE" => "READS_FILE",
        "WRITES_FILE" => "WRITES_FILE",
        "USES_FILE" => "USES_FILE",
        "CICS" => "CICS",
        "SQL_INCLUDE" => "SQL_INCLUDE",
        "EXECUTES" => "EXECUTES",
        "CONTAINS" => "CONTAINS",
        "COMPUTES" => "DERIVED_FROM",
        "MOVES_TO" => "DERIVED_FROM",
        "IMPLEMENTED_BY" => "IMPLEMENTED_BY",
        other => other,
    }
}

fn graph_node_to_entity(
    node: &GraphNode,
    source_file: &str,
    program_name: &str,
) -> Option<EstateEntity> {
    let kind = node_kind(&node.node_type)?;
    let name = if node.label.is_empty() {
        node.properties
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or(&node.id)
            .to_string()
    } else {
        node.label.clone()
    };

    let eid = match kind {
        "paragraph" => entity_id("paragraph", &format!("{program_name}.{name}")),
        "business_rule" => {
            let rule_id = node
                .properties
                .get("rule_id")
                .and_then(|v| v.as_str())
                .unwrap_or(&name);
            entity_id("business_rule", &format!("{program_name}.{rule_id}"))
        }
        "variable" => entity_id("variable", &format!("{program_name}.{name}")),
        _ => entity_id(kind, &name),
    };

    let mut props = node.properties.clone();
    props.insert(
        "graph_node_type".to_string(),
        serde_json::Value::String(node.node_type.clone()),
    );
    props.insert(
        "confidence".to_string(),
        serde_json::json!(PARSER_CONFIDENCE),
    );
    props.insert(
        "source_method".to_string(),
        serde_json::Value::String("parser".to_string()),
    );
    if !program_name.is_empty() {
        props.insert(
            "program".to_string(),
            serde_json::Value::String(program_name.to_string()),
        );
    }
    if let Some(ref src) = node.source {
        props.insert("line".to_string(), serde_json::json!(src.line));
    }
    if kind == "business_rule" {
        let rule_type = props
            .get("type")
            .cloned()
            .unwrap_or_else(|| serde_json::Value::String("CONDITION".to_string()));
        props.entry("rule_type".to_string()).or_insert(rule_type);
        props
            .entry("expression".to_string())
            .or_insert_with(|| serde_json::Value::String(String::new()));
    }

    Some(EstateEntity {
        id: eid,
        kind: kind.to_string(),
        name: name.to_uppercase(),
        properties: props,
        source_files: if source_file.is_empty() {
            vec![]
        } else {
            vec![source_file.to_string()]
        },
    })
}

fn map_edge(edge: &GraphEdge, source_file: &str) -> DependencyEdge {
    let rel = map_relationship(&edge.relationship);
    let line = edge.source.as_ref().map(|s| s.line);
    let mut props = edge.properties.clone();
    props
        .entry("confidence".to_string())
        .or_insert_with(|| serde_json::json!(PARSER_CONFIDENCE));
    props.insert(
        "source_method".to_string(),
        serde_json::Value::String("parser".to_string()),
    );
    DependencyEdge {
        from_id: edge.from_id.clone(),
        to_id: edge.to_id.clone(),
        rel_type: rel.to_string(),
        source_file: source_file.to_string(),
        line,
        properties: props,
    }
}

/// COBOL engine → estate knowledge adapter (extended graph promotion).
pub fn analyze_cobol_for_estate(
    path: &Path,
    engine: Option<&COBOLAnalysisEngine>,
) -> AdapterArtifacts {
    let p = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let ext = p
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    let content = std::fs::read_to_string(&p).unwrap_or_default();
    let line_count = content.lines().count();
    let byte_size = std::fs::metadata(&p).map(|m| m.len() as usize).unwrap_or(0);

    let default_engine = COBOLAnalysisEngine::new();
    let eng = engine.unwrap_or(&default_engine);
    let result = eng.analyze_file(&p);

    let mut artifacts = AdapterArtifacts {
        source_file: p.to_string_lossy().into_owned(),
        extension: ext,
        engine: "cobol".to_string(),
        line_count,
        byte_size,
        errors: result.errors.clone(),
        ..Default::default()
    };

    if result.graph.nodes.is_empty() {
        return artifacts;
    }

    let program_name = result
        .programs
        .first()
        .map(|p| p.program_id.to_uppercase())
        .unwrap_or_default();

    let mut id_remap: HashMap<String, String> = HashMap::new();
    for node in &result.graph.nodes {
        if let Some(ent) = graph_node_to_entity(node, &artifacts.source_file, &program_name) {
            id_remap.insert(node.id.clone(), ent.id.clone());
            artifacts.entities.push(ent);
        }
    }

    for edge in &result.graph.edges {
        let mut mapped = map_edge(edge, &artifacts.source_file);
        mapped.from_id = id_remap
            .get(&edge.from_id)
            .cloned()
            .unwrap_or_else(|| edge.from_id.clone());
        mapped.to_id = id_remap
            .get(&edge.to_id)
            .cloned()
            .unwrap_or_else(|| edge.to_id.clone());
        artifacts.edges.push(mapped);
    }

    for prog in &result.programs {
        let pname = prog.program_id.to_uppercase();
        let pid = entity_id("program", &pname);
        let is_entry = prog
            .program_type
            .as_ref()
            .map(|t| t.to_uppercase().contains("CICS"))
            .unwrap_or(false)
            || pname.ends_with("MAIN")
            || pname.contains("-MAIN");
        artifacts.is_entry_point |= is_entry;
        for ent in &mut artifacts.entities {
            if ent.id == pid {
                ent.properties
                    .insert("is_entry_point".to_string(), serde_json::json!(is_entry));
                ent.properties.insert(
                    "program_type".to_string(),
                    serde_json::json!(prog.program_type.clone().unwrap_or_default()),
                );
            }
        }
    }

    for summary in &result.summaries {
        for rule in &summary.business_rules {
            let rid = entity_id(
                "business_rule",
                &format!("{}.{}", summary.program, rule.rule_id),
            );
            artifacts.entities.push(EstateEntity {
                id: rid.clone(),
                kind: "business_rule".to_string(),
                name: rule.rule_id.to_uppercase(),
                properties: HashMap::from([
                    ("program".to_string(), serde_json::json!(summary.program)),
                    ("paragraph".to_string(), serde_json::json!(rule.paragraph)),
                    (
                        "description".to_string(),
                        serde_json::json!(rule.description),
                    ),
                    ("expression".to_string(), serde_json::json!(rule.expression)),
                    ("variables".to_string(), serde_json::json!(rule.variables)),
                    ("rule_type".to_string(), serde_json::json!(rule.rule_type)),
                    (
                        "confidence".to_string(),
                        serde_json::json!(INFERRED_CONFIDENCE),
                    ),
                    (
                        "source_method".to_string(),
                        serde_json::json!("rule_extractor"),
                    ),
                    ("line".to_string(), serde_json::Value::Null),
                ]),
                source_files: vec![artifacts.source_file.clone()],
            });
            if let Some(ref para) = rule.paragraph {
                let para_id = entity_id("paragraph", &format!("{}.{para}", summary.program));
                artifacts.edges.push(DependencyEdge {
                    from_id: rid,
                    to_id: para_id,
                    rel_type: "IMPLEMENTED_BY".to_string(),
                    source_file: artifacts.source_file.clone(),
                    line: None,
                    properties: HashMap::from([
                        (
                            "confidence".to_string(),
                            serde_json::json!(INFERRED_CONFIDENCE),
                        ),
                        (
                            "source_method".to_string(),
                            serde_json::json!("rule_extractor"),
                        ),
                    ]),
                });
            }
        }
    }

    for cb in &result.copybooks {
        add_copybook_entity(&mut artifacts, cb);
    }
    for prog in &result.programs {
        for copy in &prog.copies {
            add_copybook_from_copy(&mut artifacts, copy.name.as_str());
        }
    }

    artifacts.parse_warnings = collect_cobol_parse_warnings(&result);
    if !artifacts.parse_warnings.is_empty() {
        for ent in &mut artifacts.entities {
            if ent.kind == "program" {
                ent.properties.insert(
                    "parse_warnings".to_string(),
                    serde_json::json!(artifacts.parse_warnings.clone()),
                );
            }
        }
    }

    artifacts
}

fn collect_cobol_parse_warnings(result: &crate::output::AnalysisResult) -> Vec<String> {
    let mut warnings = Vec::new();
    for prog in &result.programs {
        for copy in &prog.copies {
            if copy.replacing.is_some() {
                warnings.push(format!(
                    "COPY {} uses REPLACING — substitution is not fully expanded in the estate graph",
                    copy.name
                ));
            }
            if copy.resolved_path.is_none() {
                warnings.push(format!(
                    "Unresolved COPY {} — copybook not found in catalog",
                    copy.name
                ));
            }
        }
    }
    for cb in &result.copybooks {
        for copy in &cb.copies {
            if copy.replacing.is_some() {
                warnings.push(format!(
                    "COPY {} uses REPLACING — substitution is not fully expanded in the estate graph",
                    copy.name
                ));
            }
            if copy.resolved_path.is_none() {
                warnings.push(format!(
                    "Unresolved COPY {} — copybook not found in catalog",
                    copy.name
                ));
            }
        }
    }
    warnings.sort();
    warnings.dedup();
    warnings
}

fn add_copybook_entity(artifacts: &mut AdapterArtifacts, cb: &CopybookNode) {
    let cid = entity_id("copybook", &cb.name);
    if !artifacts.entities.iter().any(|e| e.id == cid) {
        artifacts.entities.push(EstateEntity {
            id: cid,
            kind: "copybook".to_string(),
            name: cb.name.to_uppercase(),
            source_files: vec![artifacts.source_file.clone()],
            properties: HashMap::from([
                (
                    "defined_in".to_string(),
                    serde_json::json!(artifacts.source_file),
                ),
                (
                    "confidence".to_string(),
                    serde_json::json!(PARSER_CONFIDENCE),
                ),
            ]),
        });
    }
}

fn add_copybook_from_copy(artifacts: &mut AdapterArtifacts, name: &str) {
    let cid = entity_id("copybook", name);
    if !artifacts.entities.iter().any(|e| e.id == cid) {
        artifacts.entities.push(EstateEntity {
            id: cid,
            kind: "copybook".to_string(),
            name: name.to_uppercase(),
            source_files: vec![artifacts.source_file.clone()],
            properties: HashMap::from([
                (
                    "defined_in".to_string(),
                    serde_json::json!(artifacts.source_file),
                ),
                (
                    "confidence".to_string(),
                    serde_json::json!(PARSER_CONFIDENCE),
                ),
            ]),
        });
    }
}
