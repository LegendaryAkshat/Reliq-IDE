//! Phase 10 — Dataset lineage analysis.

use crate::models::ast::{JobNode, StepNode};

#[derive(Debug, Clone)]
pub struct LineageEdge {
    pub step: String,
    pub dataset: String,
    pub direction: String,
    pub dd_name: String,
    pub disposition: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct LineageGraph {
    pub edges: Vec<LineageEdge>,
}

fn classify_dd(step: &StepNode, dsn: &str, dd_name: &str, disp: Option<&str>) -> Vec<LineageEdge> {
    let mut edges = Vec::new();
    if dsn.is_empty() || dsn == "*" {
        return edges;
    }
    let disp_upper = disp.unwrap_or("").to_uppercase();
    if disp_upper.contains("PASS")
        || disp_upper.contains("MOD")
        || disp_upper.contains("NEW")
        || disp_upper.contains("CATLG")
    {
        edges.push(LineageEdge {
            step: step.name.clone(),
            dataset: dsn.to_string(),
            direction: "PRODUCES".to_string(),
            dd_name: dd_name.to_string(),
            disposition: disp.map(|s| s.to_string()),
        });
    }
    if disp_upper.contains("SHR") || disp_upper.contains("OLD") || disp_upper.contains("MOD") {
        edges.push(LineageEdge {
            step: step.name.clone(),
            dataset: dsn.to_string(),
            direction: "CONSUMES".to_string(),
            dd_name: dd_name.to_string(),
            disposition: disp.map(|s| s.to_string()),
        });
    }
    if disp_upper.is_empty() {
        edges.push(LineageEdge {
            step: step.name.clone(),
            dataset: dsn.to_string(),
            direction: "USES".to_string(),
            dd_name: dd_name.to_string(),
            disposition: None,
        });
    }
    edges
}

pub fn build_lineage(job: &JobNode) -> LineageGraph {
    let mut graph = LineageGraph::default();
    for step in &job.steps {
        for dd in &step.exec_node.dds {
            if let Some(ref dsn) = dd.dsn {
                graph
                    .edges
                    .extend(classify_dd(step, dsn, &dd.name, dd.disposition.as_deref()));
            }
        }
    }
    graph
}
