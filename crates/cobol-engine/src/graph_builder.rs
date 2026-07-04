use std::collections::HashMap;

use crate::analyzers::{build_data_lineage, build_error_flow, extract_business_rules};
use crate::models::{
    COBOLGraph, CopybookNode, GraphEdge, GraphNode, ProgramNode, SourceSpan, VariableNode,
};

fn nid(node_type: &str, label: &str) -> String {
    format!("{}:{}", node_type, label.to_uppercase())
}

fn add(graph: &mut COBOLGraph, node: GraphNode) -> String {
    graph.add_node(node)
}

fn edge(
    graph: &mut COBOLGraph,
    from_id: &str,
    to_id: &str,
    rel: &str,
    props: HashMap<String, serde_json::Value>,
    source: Option<SourceSpan>,
) {
    graph.add_edge(GraphEdge {
        from_id: from_id.to_string(),
        to_id: to_id.to_string(),
        relationship: rel.to_string(),
        properties: props,
        source,
    });
}

fn json_props(pairs: &[(&str, serde_json::Value)]) -> HashMap<String, serde_json::Value> {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.clone()))
        .collect()
}

/// Full enterprise dependency graph for a single COBOL program.
pub fn build_graph(program: &ProgramNode, source_file: &str) -> COBOLGraph {
    let mut graph = COBOLGraph::default();
    let pid = &program.program_id;
    let prog_nid = nid("Program", pid);

    add(
        &mut graph,
        GraphNode {
            id: prog_nid.clone(),
            label: pid.clone(),
            node_type: "Program".to_string(),
            properties: json_props(&[
                ("program_type", serde_json::json!(program.program_type)),
                ("author", serde_json::json!(program.author)),
                ("source_file", serde_json::json!(source_file)),
                (
                    "paragraph_count",
                    serde_json::json!(program.paragraphs.len()),
                ),
                (
                    "working_storage_count",
                    serde_json::json!(program.working_storage.len()),
                ),
            ]),
            source: Some(program.span.clone()),
        },
    );

    for copy in &program.copies {
        let cid = nid("Copybook", &copy.name);
        add(
            &mut graph,
            GraphNode {
                id: cid.clone(),
                label: copy.name.clone(),
                node_type: "Copybook".to_string(),
                properties: json_props(&[
                    ("library", serde_json::json!(copy.library)),
                    ("resolved_path", serde_json::json!(copy.resolved_path)),
                ]),
                source: Some(copy.span.clone()),
            },
        );
        edge(
            &mut graph,
            &prog_nid,
            &cid,
            "USES_COPYBOOK",
            HashMap::new(),
            Some(copy.span.clone()),
        );
        edge(
            &mut graph,
            &prog_nid,
            &cid,
            "COPY",
            HashMap::new(),
            Some(copy.span.clone()),
        );
    }

    for fdef in &program.files {
        let fid = nid("File", &fdef.name);
        add(
            &mut graph,
            GraphNode {
                id: fid.clone(),
                label: fdef.name.clone(),
                node_type: "File".to_string(),
                properties: json_props(&[
                    ("assign_to", serde_json::json!(fdef.assign_to)),
                    ("organization", serde_json::json!(fdef.organization)),
                    ("access_mode", serde_json::json!(fdef.access_mode)),
                ]),
                source: fdef.span.clone(),
            },
        );
        edge(
            &mut graph,
            &prog_nid,
            &fid,
            "USES_FILE",
            HashMap::new(),
            fdef.span.clone(),
        );
    }

    let all_vars: Vec<&VariableNode> = program
        .working_storage
        .iter()
        .chain(program.linkage_section.iter())
        .chain(program.local_storage.iter())
        .collect();
    add_var_nodes(&mut graph, &all_vars, &prog_nid, pid);

    let para_set: std::collections::HashSet<String> = program
        .paragraphs
        .iter()
        .map(|p| p.name.to_uppercase())
        .collect();

    for para in &program.paragraphs {
        let par_nid = nid("Paragraph", &format!("{pid}.{}", para.name));
        add(
            &mut graph,
            GraphNode {
                id: par_nid.clone(),
                label: para.name.clone(),
                node_type: "Paragraph".to_string(),
                properties: json_props(&[
                    ("section", serde_json::json!(para.section)),
                    ("line", serde_json::json!(para.span.line)),
                    ("line_end", serde_json::json!(para.line_end)),
                    ("stop_run", serde_json::json!(para.stop_run)),
                    ("goback", serde_json::json!(para.goback)),
                ]),
                source: Some(para.span.clone()),
            },
        );
        edge(
            &mut graph,
            &prog_nid,
            &par_nid,
            "CONTAINS",
            HashMap::new(),
            Some(para.span.clone()),
        );

        for call in &para.calls {
            let call_nid = nid("CalledProgram", &call.program);
            add(
                &mut graph,
                GraphNode {
                    id: call_nid.clone(),
                    label: call.program.clone(),
                    node_type: "CalledProgram".to_string(),
                    properties: json_props(&[("is_dynamic", serde_json::json!(call.is_dynamic))]),
                    source: Some(call.span.clone()),
                },
            );
            edge(
                &mut graph,
                &par_nid,
                &call_nid,
                "CALLS",
                json_props(&[("is_dynamic", serde_json::json!(call.is_dynamic))]),
                Some(call.span.clone()),
            );
            edge(
                &mut graph,
                &prog_nid,
                &call_nid,
                "CALLS",
                json_props(&[("is_dynamic", serde_json::json!(call.is_dynamic))]),
                Some(call.span.clone()),
            );
        }

        for perf in &para.performs {
            if perf.is_goto {
                continue;
            }
            let tgt_nid = nid("Paragraph", &format!("{pid}.{}", perf.target));
            edge(
                &mut graph,
                &par_nid,
                &tgt_nid,
                "PERFORMS",
                json_props(&[("thru", serde_json::json!(perf.thru))]),
                Some(perf.span.clone()),
            );
        }

        for gt in &para.gotos {
            if !para_set.contains(&gt.target.to_uppercase()) {
                continue;
            }
            let tgt_nid = nid("Paragraph", &format!("{pid}.{}", gt.target));
            edge(
                &mut graph,
                &par_nid,
                &tgt_nid,
                "GOTO",
                HashMap::new(),
                Some(gt.span.clone()),
            );
        }

        for io in &para.io_ops {
            let fid = nid("File", &io.file_name);
            add(
                &mut graph,
                GraphNode {
                    id: fid.clone(),
                    label: io.file_name.clone(),
                    node_type: "File".to_string(),
                    properties: HashMap::new(),
                    source: None,
                },
            );
            let rel = io_rel(&io.operation);
            edge(
                &mut graph,
                &par_nid,
                &fid,
                &rel,
                json_props(&[("operation", serde_json::json!(io.operation))]),
                Some(io.span.clone()),
            );
            if io.operation == "READ" {
                edge(
                    &mut graph,
                    &par_nid,
                    &fid,
                    "READS",
                    HashMap::new(),
                    Some(io.span.clone()),
                );
            } else if io.operation == "WRITE" || io.operation == "REWRITE" {
                edge(
                    &mut graph,
                    &par_nid,
                    &fid,
                    "WRITES",
                    HashMap::new(),
                    Some(io.span.clone()),
                );
            }
        }

        for block in &para.exec_blocks {
            if block.kind == "SQL" {
                for tbl in &block.tables {
                    let tid = nid("Db2Table", tbl);
                    add(
                        &mut graph,
                        GraphNode {
                            id: tid.clone(),
                            label: tbl.clone(),
                            node_type: "Db2Table".to_string(),
                            properties: json_props(&[(
                                "command",
                                serde_json::json!(block.command),
                            )]),
                            source: Some(block.span.clone()),
                        },
                    );
                    let db2_rel = sql_rel(block.command.as_deref());
                    edge(
                        &mut graph,
                        &par_nid,
                        &tid,
                        &db2_rel,
                        json_props(&[("command", serde_json::json!(block.command))]),
                        Some(block.span.clone()),
                    );
                    edge(
                        &mut graph,
                        &par_nid,
                        &tid,
                        "SQL",
                        HashMap::new(),
                        Some(block.span.clone()),
                    );
                }
                for inc in &block.includes {
                    let iid = nid("SqlInclude", inc);
                    add(
                        &mut graph,
                        GraphNode {
                            id: iid.clone(),
                            label: inc.clone(),
                            node_type: "SqlInclude".to_string(),
                            properties: HashMap::new(),
                            source: Some(block.span.clone()),
                        },
                    );
                    edge(
                        &mut graph,
                        &par_nid,
                        &iid,
                        "SQL_INCLUDE",
                        HashMap::new(),
                        Some(block.span.clone()),
                    );
                }
            } else if block.kind == "CICS" {
                for res in &block.resources {
                    let rid = nid("CicsResource", res);
                    add(
                        &mut graph,
                        GraphNode {
                            id: rid.clone(),
                            label: res.clone(),
                            node_type: "CicsResource".to_string(),
                            properties: json_props(&[(
                                "command",
                                serde_json::json!(block.command),
                            )]),
                            source: Some(block.span.clone()),
                        },
                    );
                    edge(
                        &mut graph,
                        &par_nid,
                        &rid,
                        "CICS",
                        json_props(&[("command", serde_json::json!(block.command))]),
                        Some(block.span.clone()),
                    );
                }
            } else if block.kind == "DLI" {
                for seg in &block.segments {
                    let seg_nid = nid("ImsSegment", seg);
                    add(
                        &mut graph,
                        GraphNode {
                            id: seg_nid.clone(),
                            label: seg.clone(),
                            node_type: "ImsSegment".to_string(),
                            properties: json_props(&[
                                ("command", serde_json::json!(block.command)),
                                ("pcb", serde_json::json!(block.pcb_name)),
                            ]),
                            source: Some(block.span.clone()),
                        },
                    );
                    let ims_rel = ims_rel(block.command.as_deref());
                    edge(
                        &mut graph,
                        &par_nid,
                        &seg_nid,
                        &ims_rel,
                        json_props(&[("operation", serde_json::json!(block.command))]),
                        Some(block.span.clone()),
                    );
                }
                if block.command.as_deref() == Some("CHKP") {
                    edge(
                        &mut graph,
                        &par_nid,
                        &prog_nid,
                        "CHECKPOINTS",
                        HashMap::new(),
                        Some(block.span.clone()),
                    );
                }
            }
        }

        for lp in &para.loops {
            let lnid = nid("Loop", &format!("{pid}.{}.{}", para.name, lp.span.line));
            add(
                &mut graph,
                GraphNode {
                    id: lnid.clone(),
                    label: format!("{} loop", lp.loop_type),
                    node_type: "Loop".to_string(),
                    properties: json_props(&[
                        ("loop_type", serde_json::json!(lp.loop_type)),
                        ("condition", serde_json::json!(lp.condition)),
                        ("target", serde_json::json!(lp.target)),
                    ]),
                    source: Some(lp.span.clone()),
                },
            );
            edge(
                &mut graph,
                &par_nid,
                &lnid,
                "ENTERS_LOOP",
                HashMap::new(),
                Some(lp.span.clone()),
            );
            if let Some(ref tgt) = lp.target {
                let tgt_nid = nid("Paragraph", &format!("{pid}.{tgt}"));
                edge(
                    &mut graph,
                    &lnid,
                    &tgt_nid,
                    "PERFORMS",
                    HashMap::new(),
                    Some(lp.span.clone()),
                );
            }
        }

        for eh in &para.error_handlers {
            let eh_nid = nid(
                "ErrorHandler",
                &format!("{pid}.{}.{}", para.name, eh.handler_type),
            );
            add(
                &mut graph,
                GraphNode {
                    id: eh_nid.clone(),
                    label: eh.handler_type.clone(),
                    node_type: "ErrorHandler".to_string(),
                    properties: json_props(&[
                        ("handler_type", serde_json::json!(eh.handler_type)),
                        ("context", serde_json::json!(eh.context)),
                    ]),
                    source: Some(eh.span.clone()),
                },
            );
            edge(
                &mut graph,
                &par_nid,
                &eh_nid,
                "ON_ERROR",
                HashMap::new(),
                Some(eh.span.clone()),
            );
            if let Some(ref hp) = eh.handler_paragraph {
                let hp_nid = nid("Paragraph", &format!("{pid}.{hp}"));
                edge(
                    &mut graph,
                    &eh_nid,
                    &hp_nid,
                    "PERFORMS",
                    HashMap::new(),
                    Some(eh.span.clone()),
                );
            }
        }
    }

    let dlg = build_data_lineage(program);
    for e in &dlg.edges {
        let src_nid = nid("Variable", &format!("{pid}.{}", e.source));
        let tgt_nid = nid("Variable", &format!("{pid}.{}", e.target));
        add(
            &mut graph,
            GraphNode {
                id: src_nid.clone(),
                label: e.source.clone(),
                node_type: "Variable".to_string(),
                properties: HashMap::new(),
                source: None,
            },
        );
        add(
            &mut graph,
            GraphNode {
                id: tgt_nid.clone(),
                label: e.target.clone(),
                node_type: "Variable".to_string(),
                properties: HashMap::new(),
                source: None,
            },
        );
        let rel = if e.operation == "MOVE" {
            "MOVES_TO"
        } else {
            "DERIVED_FROM"
        };
        let expr = e.expression.as_deref().unwrap_or("");
        edge(
            &mut graph,
            &src_nid,
            &tgt_nid,
            rel,
            json_props(&[
                ("operation", serde_json::json!(e.operation)),
                ("paragraph", serde_json::json!(e.paragraph)),
                (
                    "expression",
                    serde_json::json!(&expr.chars().take(120).collect::<String>()),
                ),
            ]),
            None,
        );
    }

    let rules = extract_business_rules(program);
    for rule in &rules {
        let rnid = nid("BusinessRule", &rule.rule_id);
        add(
            &mut graph,
            GraphNode {
                id: rnid.clone(),
                label: rule.description.chars().take(60).collect(),
                node_type: "BusinessRule".to_string(),
                properties: json_props(&[
                    ("rule_type", serde_json::json!(rule.rule_type)),
                    (
                        "expression",
                        serde_json::json!(rule.expression.chars().take(200).collect::<String>()),
                    ),
                    (
                        "variables",
                        serde_json::json!(rule.variables.iter().take(10).collect::<Vec<_>>()),
                    ),
                ]),
                source: None,
            },
        );
        edge(
            &mut graph,
            &prog_nid,
            &rnid,
            "EVALUATES",
            HashMap::new(),
            None,
        );
        if let Some(ref para_name) = rule.paragraph {
            let par_nid = nid("Paragraph", &format!("{pid}.{para_name}"));
            edge(
                &mut graph,
                &par_nid,
                &rnid,
                "TRIGGERS",
                HashMap::new(),
                None,
            );
        }
    }

    let efg = build_error_flow(program);
    for abend in &efg.abend_paragraphs {
        let abend_nid = nid("Paragraph", &format!("{pid}.{abend}"));
        edge(
            &mut graph,
            &prog_nid,
            &abend_nid,
            "ON_ERROR",
            HashMap::new(),
            None,
        );
    }

    graph
}

fn add_var_nodes(graph: &mut COBOLGraph, variables: &[&VariableNode], prog_nid: &str, pid: &str) {
    for var in variables {
        let vid = nid("Variable", &format!("{pid}.{}", var.name));
        add(
            graph,
            GraphNode {
                id: vid.clone(),
                label: var.name.clone(),
                node_type: "Variable".to_string(),
                properties: json_props(&[
                    ("level", serde_json::json!(var.level)),
                    ("pic", serde_json::json!(var.pic)),
                    ("section", serde_json::json!(var.section)),
                    ("redefines", serde_json::json!(var.redefines)),
                    ("occurs", serde_json::json!(var.occurs)),
                    ("usage", serde_json::json!(var.usage)),
                ]),
                source: Some(var.span.clone()),
            },
        );
        edge(graph, prog_nid, &vid, "CONTAINS", HashMap::new(), None);

        if let Some(ref red) = var.redefines {
            let red_nid = nid("Variable", &format!("{pid}.{red}"));
            edge(graph, &vid, &red_nid, "REFERENCES", HashMap::new(), None);
        }

        for cond in &var.conditions {
            let cnid = nid("Condition", &format!("{pid}.{}", cond.name));
            add(
                graph,
                GraphNode {
                    id: cnid.clone(),
                    label: cond.name.clone(),
                    node_type: "Condition".to_string(),
                    properties: json_props(&[
                        (
                            "values",
                            serde_json::json!(cond.values.iter().take(10).collect::<Vec<_>>()),
                        ),
                        ("parent", serde_json::json!(var.name)),
                    ]),
                    source: Some(cond.span.clone()),
                },
            );
            edge(graph, &vid, &cnid, "CONTAINS", HashMap::new(), None);
        }

        let child_refs: Vec<&VariableNode> = var.children.iter().collect();
        add_var_nodes(graph, &child_refs, prog_nid, pid);
    }
}

fn io_rel(operation: &str) -> String {
    match operation.to_uppercase().as_str() {
        "READ" => "READS_FILE".to_string(),
        "WRITE" => "WRITES_FILE".to_string(),
        "REWRITE" => "REWRITES_FILE".to_string(),
        "DELETE" => "DELETES_FILE".to_string(),
        _ => "USES_FILE".to_string(),
    }
}

fn sql_rel(command: Option<&str>) -> String {
    match command.unwrap_or("").to_uppercase().as_str() {
        "SELECT" => "READS_TABLE".to_string(),
        "INSERT" => "WRITES_TABLE".to_string(),
        "UPDATE" => "UPDATES_TABLE".to_string(),
        "DELETE" => "DELETES_TABLE".to_string(),
        "MERGE" => "UPDATES_TABLE".to_string(),
        _ => "READS_TABLE".to_string(),
    }
}

fn ims_rel(command: Option<&str>) -> String {
    match command.unwrap_or("").to_uppercase().as_str() {
        "GN" | "GNP" | "GU" | "GHU" => "READS_SEGMENT".to_string(),
        "ISRT" => "INSERTS_SEGMENT".to_string(),
        "REPL" => "UPDATES_SEGMENT".to_string(),
        "DLET" => "DELETES_SEGMENT".to_string(),
        _ => "READS_SEGMENT".to_string(),
    }
}

pub fn build_copybook_graph(copybook: &CopybookNode, source_file: &str) -> COBOLGraph {
    let mut graph = COBOLGraph::default();
    let cb_id = nid("Copybook", &copybook.name);
    add(
        &mut graph,
        GraphNode {
            id: cb_id.clone(),
            label: copybook.name.clone(),
            node_type: "Copybook".to_string(),
            properties: json_props(&[
                ("source_file", serde_json::json!(source_file)),
                ("is_copybook", serde_json::json!(true)),
            ]),
            source: Some(copybook.span.clone()),
        },
    );
    for copy in &copybook.copies {
        let nested_id = nid("Copybook", &copy.name);
        add(
            &mut graph,
            GraphNode {
                id: nested_id.clone(),
                label: copy.name.clone(),
                node_type: "Copybook".to_string(),
                properties: HashMap::new(),
                source: Some(copy.span.clone()),
            },
        );
        edge(
            &mut graph,
            &cb_id,
            &nested_id,
            "USES_COPYBOOK",
            HashMap::new(),
            Some(copy.span.clone()),
        );
        edge(
            &mut graph,
            &cb_id,
            &nested_id,
            "COPY",
            HashMap::new(),
            Some(copy.span.clone()),
        );
    }
    graph
}

pub fn merge_graphs(graphs: &[COBOLGraph]) -> COBOLGraph {
    let mut merged = COBOLGraph::default();
    let mut seen = std::collections::HashSet::new();
    for g in graphs {
        for n in &g.nodes {
            if seen.insert(n.id.clone()) {
                merged.nodes.push(n.clone());
            }
        }
        merged.edges.extend(g.edges.clone());
    }
    merged
}
