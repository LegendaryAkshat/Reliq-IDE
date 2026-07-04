//! JCL engine → estate knowledge adapter.

use std::collections::HashMap;
use std::path::Path;

use reliq_workspace::{DependencyEdge, EstateEntity, entity_id};

use crate::engine::JCLAnalysisEngine;
use crate::models::graph::JCLGraph;
use crate::models::output::AnalysisResult;

/// Normalized output from JCL analysis for estate indexing.
#[derive(Debug, Clone, Default)]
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
}

fn node_kind(node_type: &str) -> Option<&'static str> {
    match node_type {
        "Job" | "JclJob" => Some("jcl_job"),
        "Step" | "JclStep" => Some("jcl_step"),
        "Program" => Some("program"),
        "PROC" | "Proc" => Some("jcl_proc"),
        "Dataset" | "DD" => Some("dataset"),
        _ => None,
    }
}

fn graph_node_name(node: &crate::models::graph::GraphNode) -> String {
    if !node.label.is_empty() {
        return node.label.to_uppercase();
    }
    node.properties
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or(&node.id)
        .to_uppercase()
}

fn properties_to_map(
    props: &HashMap<String, serde_json::Value>,
) -> HashMap<String, serde_json::Value> {
    props.clone()
}

/// Build estate artifacts from an already-computed JCL analysis (avoids double parse).
pub fn artifacts_from_jcl_analysis(path: &Path, result: &AnalysisResult) -> AdapterArtifacts {
    let p = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let ext = p
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let line_count = std::fs::read_to_string(&p)
        .map(|c| c.lines().count())
        .unwrap_or(0);
    let byte_size = std::fs::metadata(&p).map(|m| m.len() as usize).unwrap_or(0);

    let mut artifacts = AdapterArtifacts {
        source_file: p.to_string_lossy().to_string(),
        extension: ext.clone(),
        engine: "jcl".to_string(),
        line_count,
        byte_size,
        is_entry_point: ext == "jcl",
        errors: result.errors.clone(),
        ..Default::default()
    };

    if result.graph.nodes.is_empty() {
        return artifacts;
    }

    let id_remap = remap_graph(&result.graph, &p.to_string_lossy(), &mut artifacts);
    build_edges(
        &result.graph,
        &p.to_string_lossy(),
        &id_remap,
        &mut artifacts,
    );
    artifacts
}

/// Analyze a JCL file and produce estate adapter artifacts.
pub fn analyze_jcl_for_estate(
    path: &Path,
    engine: Option<&mut JCLAnalysisEngine>,
) -> AdapterArtifacts {
    let p = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let ext = p
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let content = std::fs::read_to_string(&p).unwrap_or_default();
    let line_count = content.lines().count();
    let byte_size = std::fs::metadata(&p).map(|m| m.len() as usize).unwrap_or(0);

    let mut eng = JCLAnalysisEngine::new();
    let result = if let Some(e) = engine {
        e.analyze_file(&p)
    } else {
        eng.analyze_file(&p)
    };

    let mut artifacts = AdapterArtifacts {
        source_file: p.to_string_lossy().to_string(),
        extension: ext.clone(),
        engine: "jcl".to_string(),
        line_count,
        byte_size,
        is_entry_point: ext == "jcl",
        errors: result.errors.clone(),
        ..Default::default()
    };

    if result.graph.nodes.is_empty() {
        return artifacts;
    }

    let id_remap = remap_graph(&result.graph, &p.to_string_lossy(), &mut artifacts);
    build_edges(
        &result.graph,
        &p.to_string_lossy(),
        &id_remap,
        &mut artifacts,
    );

    artifacts
}

fn remap_graph(
    graph: &JCLGraph,
    source_file: &str,
    artifacts: &mut AdapterArtifacts,
) -> HashMap<String, String> {
    let mut id_remap = HashMap::new();
    for node in &graph.nodes {
        let Some(kind) = node_kind(&node.node_type) else {
            continue;
        };
        let name = graph_node_name(node);
        let eid = entity_id(kind, &name);
        id_remap.insert(node.id.clone(), eid.clone());
        artifacts.entities.push(EstateEntity {
            id: eid,
            kind: kind.to_string(),
            name,
            properties: properties_to_map(&node.properties),
            source_files: vec![source_file.to_string()],
            line_count: 0,
        });
    }
    id_remap
}

fn build_edges(
    graph: &JCLGraph,
    source_file: &str,
    id_remap: &HashMap<String, String>,
    artifacts: &mut AdapterArtifacts,
) {
    for edge in &graph.edges {
        let line = edge.source.as_ref().map(|s| s.line);
        artifacts.edges.push(DependencyEdge {
            from_id: id_remap
                .get(&edge.from_id)
                .cloned()
                .unwrap_or_else(|| edge.from_id.clone()),
            to_id: id_remap
                .get(&edge.to_id)
                .cloned()
                .unwrap_or_else(|| edge.to_id.clone()),
            rel_type: edge.relationship.clone(),
            source_file: source_file.to_string(),
            line,
            properties: properties_to_map(&edge.properties),
            user_asserted: false,
        });
    }
}
