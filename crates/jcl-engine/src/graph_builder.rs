//! Phase 15 — Enterprise dependency graph builder.

use std::collections::{HashMap, HashSet};

use crate::analyzers::{build_lineage, detect_utility};
use crate::models::ast::JobNode;
use crate::models::graph::{GraphEdge, GraphNode, JCLGraph};

fn nid(node_type: &str, label: &str) -> String {
    format!("{}:{}", node_type, label.to_uppercase())
}

pub fn build_graph(job: &JobNode, source_file: &str) -> JCLGraph {
    let mut graph = JCLGraph::default();
    let job_id = nid("Job", &job.name);
    let mut job_props = HashMap::new();
    if let Some(ref c) = job.job_class {
        job_props.insert("class".to_string(), serde_json::json!(c));
    }
    if let Some(ref m) = job.msgclass {
        job_props.insert("msgclass".to_string(), serde_json::json!(m));
    }
    if let Some(ref r) = job.region {
        job_props.insert("region".to_string(), serde_json::json!(r));
    }
    job_props.insert(
        "source_file".to_string(),
        serde_json::json!(source_file),
    );
    graph.add_node(GraphNode {
        id: job_id.clone(),
        label: job.name.clone(),
        node_type: "Job".to_string(),
        properties: job_props,
        source: Some(job.span.clone()),
    });

    let lineage = build_lineage(job);

    for step in &job.steps {
        let step_id = nid("Step", &format!("{}.{}", job.name, step.name));
        let mut step_props = HashMap::new();
        step_props.insert("job".to_string(), serde_json::json!(job.name));
        if let Some(ref proc) = step.original_proc {
            step_props.insert("expanded_from".to_string(), serde_json::json!(proc));
        }
        graph.add_node(GraphNode {
            id: step_id.clone(),
            label: step.name.clone(),
            node_type: "Step".to_string(),
            properties: step_props,
            source: Some(step.span.clone()),
        });
        graph.add_edge(GraphEdge {
            from_id: job_id.clone(),
            to_id: step_id.clone(),
            relationship: "CONTAINS".to_string(),
            properties: HashMap::new(),
            source: Some(step.span.clone()),
        });

        let pgm = step.exec_node.pgm.as_deref();
        let proc = step
            .exec_node
            .proc
            .as_deref()
            .or(step.original_proc.as_deref());

        if let Some(proc_name) = proc {
            if step.exec_node.is_proc_invocation && !step.expanded {
                let proc_id = nid("PROC", proc_name);
                graph.add_node(GraphNode {
                    id: proc_id.clone(),
                    label: proc_name.to_string(),
                    node_type: "PROC".to_string(),
                    properties: HashMap::new(),
                    source: None,
                });
                graph.add_edge(GraphEdge {
                    from_id: step_id.clone(),
                    to_id: proc_id,
                    relationship: "INVOKES".to_string(),
                    properties: HashMap::new(),
                    source: Some(step.span.clone()),
                });
            }
        }

        if let Some(pgm_name) = pgm {
            let util = detect_utility(step);
            let node_type = if util.is_some() { "Utility" } else { "Program" };
            let prog_id = nid(node_type, pgm_name);
            let mut prog_props = HashMap::new();
            if let Some(u) = util {
                prog_props.insert("utility_type".to_string(), serde_json::json!(u));
            }
            graph.add_node(GraphNode {
                id: prog_id.clone(),
                label: pgm_name.to_string(),
                node_type: node_type.to_string(),
                properties: prog_props,
                source: Some(step.span.clone()),
            });
            graph.add_edge(GraphEdge {
                from_id: step_id.clone(),
                to_id: prog_id.clone(),
                relationship: "EXECUTES".to_string(),
                properties: HashMap::new(),
                source: Some(step.span.clone()),
            });
            graph.add_edge(GraphEdge {
                from_id: job_id.clone(),
                to_id: prog_id,
                relationship: "EXECUTES".to_string(),
                properties: HashMap::new(),
                source: Some(step.span.clone()),
            });
        }

        for dd in &step.exec_node.dds {
            let dd_id = nid("DD", &format!("{}.{}", step.name, dd.name));
            let mut dd_props = HashMap::new();
            if let Some(ref dsn) = dd.dsn {
                dd_props.insert("dsn".to_string(), serde_json::json!(dsn));
            }
            if let Some(ref disp) = dd.disposition {
                dd_props.insert("disposition".to_string(), serde_json::json!(disp));
            }
            graph.add_node(GraphNode {
                id: dd_id.clone(),
                label: dd.name.clone(),
                node_type: "DD".to_string(),
                properties: dd_props,
                source: Some(dd.span.clone()),
            });
            graph.add_edge(GraphEdge {
                from_id: step_id.clone(),
                to_id: dd_id.clone(),
                relationship: "USES".to_string(),
                properties: HashMap::new(),
                source: Some(dd.span.clone()),
            });

            if let Some(ref dsn) = dd.dsn {
                if !dd.is_sysout && !dd.is_dummy {
                    let dsn_id = nid("Dataset", dsn);
                    let mut dsn_props = HashMap::new();
                    dsn_props.insert("is_temp".to_string(), serde_json::json!(dd.is_temp));
                    graph.add_node(GraphNode {
                        id: dsn_id.clone(),
                        label: dsn.clone(),
                        node_type: "Dataset".to_string(),
                        properties: dsn_props,
                        source: Some(dd.span.clone()),
                    });
                    graph.add_edge(GraphEdge {
                        from_id: dd_id.clone(),
                        to_id: dsn_id.clone(),
                        relationship: "FOUND_IN".to_string(),
                        properties: HashMap::new(),
                        source: Some(dd.span.clone()),
                    });

                    let disp_upper = dd.disposition.as_deref().unwrap_or("").to_uppercase();
                    let rel = if disp_upper.contains("SHR") {
                        "READS"
                    } else if ["NEW", "MOD", "PASS", "CATLG"]
                        .iter()
                        .any(|x| disp_upper.contains(x))
                    {
                        "WRITES"
                    } else {
                        "USES"
                    };
                    graph.add_edge(GraphEdge {
                        from_id: step_id.clone(),
                        to_id: dsn_id,
                        relationship: rel.to_string(),
                        properties: HashMap::new(),
                        source: Some(dd.span.clone()),
                    });
                }
            }
        }
    }

    for edge in lineage.edges {
        let step_id = nid("Step", &format!("{}.{}", job.name, edge.step));
        let dsn_id = nid("Dataset", &edge.dataset);
        let rel = if edge.direction == "PRODUCES" || edge.direction == "CONSUMES" {
            edge.direction
        } else {
            "USES".to_string()
        };
        let mut props = HashMap::new();
        props.insert("dd".to_string(), serde_json::json!(edge.dd_name));
        graph.add_edge(GraphEdge {
            from_id: step_id,
            to_id: dsn_id,
            relationship: rel,
            properties: props,
            source: None,
        });
    }

    graph
}

pub fn merge_graphs(graphs: &[JCLGraph]) -> JCLGraph {
    let mut merged = JCLGraph::default();
    let mut seen_nodes: HashSet<String> = HashSet::new();
    for g in graphs {
        for n in &g.nodes {
            if seen_nodes.insert(n.id.clone()) {
                merged.nodes.push(n.clone());
            }
        }
        merged.edges.extend(g.edges.iter().cloned());
    }
    merged
}
