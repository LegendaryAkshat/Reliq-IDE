//! Build strongly typed AST from parse tree.

use std::collections::HashMap;

use crate::models::ast::{
    CommentNode, ControlStatementNode, DDNode, ExecNode, InstreamDataNode, JobNode, ParameterNode,
    ProcNode, StepNode,
};
use crate::models::source::{NormalizedLine, SourceSpan};
use crate::normalize::normalize_source;
use crate::parser::parser::{ParseItem, ParseParameter, ParseTree};
use crate::parser::JCLParser;

const CONTROL_OPS: &[&str] = &[
    "JCLLIB", "SET", "INCLUDE", "IF", "ELSE", "ENDIF", "OUTPUT", "COMMAND", "XMIT", "JCL",
];

fn push_step(root: &mut Option<AstRoot>, inside_proc: bool, step: StepNode) {
    match root {
        Some(AstRoot::Proc(proc)) if inside_proc => proc.steps.push(step),
        Some(AstRoot::Job(job)) => job.steps.push(step),
        _ => {}
    }
}

fn push_dd(root: &mut Option<AstRoot>, inside_proc: bool, dd: DDNode) {
    match root {
        Some(AstRoot::Proc(proc)) if inside_proc => {
            if let Some(step) = proc.steps.last_mut() {
                step.exec_node.dds.push(dd);
            }
        }
        Some(AstRoot::Job(job)) => {
            if let Some(step) = job.steps.last_mut() {
                step.exec_node.dds.push(dd);
            }
        }
        _ => {}
    }
}

fn attach_instream(
    root: &mut Option<AstRoot>,
    inside_proc: bool,
    lines: Vec<String>,
    span: SourceSpan,
) {
    match root {
        Some(AstRoot::Proc(proc)) if inside_proc => {
            if let Some(step) = proc.steps.last_mut() {
                if let Some(dd) = step.exec_node.dds.last_mut() {
                    dd.instream = Some(InstreamDataNode {
                        dd_name: dd.name.clone(),
                        lines,
                        span,
                    });
                }
            }
        }
        Some(AstRoot::Job(job)) => {
            if let Some(step) = job.steps.last_mut() {
                if let Some(dd) = step.exec_node.dds.last_mut() {
                    dd.instream = Some(InstreamDataNode {
                        dd_name: dd.name.clone(),
                        lines,
                        span,
                    });
                }
            }
        }
        _ => {}
    }
}

fn param_node(p: &ParseParameter, span: SourceSpan) -> ParameterNode {
    let is_sym = p.value.starts_with('&') || p.value.contains('&');
    ParameterNode {
        name: p.name.clone(),
        value: p.value.clone(),
        raw: p.raw.clone(),
        span,
        resolved_value: None,
        resolution_source: None,
        is_symbolic: is_sym,
    }
}

fn extract_exec_fields(exec_node: &mut ExecNode) {
    let params: Vec<_> = exec_node.parameters.clone();
    let mut positional_proc = false;
    for p in &params {
        let key = p.name.as_deref().unwrap_or("").to_uppercase();
        let val = &p.value;
        match key.as_str() {
            "PGM" => exec_node.pgm = Some(val.clone()),
            "PROC" => exec_node.proc = Some(val.clone()),
            "PARM" => exec_node.parm = Some(val.clone()),
            "REGION" => exec_node.region = Some(val.clone()),
            "COND" => exec_node.cond = Some(val.clone()),
            _ => {}
        }
    }
    for p in &params {
        let key = p.name.as_deref().unwrap_or("").to_uppercase();
        let val = &p.value;
        if key.is_empty() && exec_node.proc.is_none() && exec_node.pgm.is_none() {
            exec_node.proc = Some(val.clone());
            exec_node.is_proc_invocation = true;
            positional_proc = true;
        } else if !key.is_empty() && positional_proc {
            exec_node.proc_params.insert(key, val.clone());
        }
    }
    if exec_node.proc.is_some() && exec_node.pgm.is_none() {
        exec_node.is_proc_invocation = true;
    }
}

fn extract_dd_fields(dd: &mut DDNode) {
    for p in &dd.parameters {
        let key = p.name.as_deref().unwrap_or("").to_uppercase();
        let val = &p.value;
        match key.as_str() {
            "DSN" => {
                dd.dsn = Some(val.clone());
                dd.is_temp = val.starts_with("&&");
            }
            "DISP" => dd.disposition = Some(val.clone()),
            _ if p.name.is_none() && val.to_uppercase() == "DUMMY" => dd.is_dummy = true,
            _ if key == "SYSOUT" || (p.name.is_none() && val == "*") => dd.is_sysout = true,
            _ => {}
        }
    }
}

fn extract_job_fields(job: &mut JobNode) {
    for p in &job.parameters {
        let key = p.name.as_deref().unwrap_or("").to_uppercase();
        let val = &p.value;
        match key.as_str() {
            "CLASS" => job.job_class = Some(val.clone()),
            "MSGCLASS" => job.msgclass = Some(val.clone()),
            "MSGLEVEL" => job.msglevel = Some(val.clone()),
            "REGION" => job.region = Some(val.clone()),
            "TIME" => job.time_limit = Some(val.clone()),
            "NOTIFY" => job.notify = Some(val.clone()),
            _ if p.name.is_none() && job.accounting.is_none() => {
                job.accounting = Some(val.clone());
            }
            _ => {}
        }
    }
}

fn extract_proc_defaults(proc: &mut ProcNode) {
    for p in &proc.parameters {
        if let Some(ref name) = p.name {
            proc.defaults.insert(name.to_uppercase(), p.value.clone());
            if p.value.starts_with('&') || p.value.contains('&') {
                let sym = p
                    .value
                    .trim_start_matches('&')
                    .split('.')
                    .next()
                    .unwrap_or("")
                    .to_uppercase();
                if !sym.is_empty() && !proc.symbolics.contains(&sym) {
                    proc.symbolics.push(sym);
                }
            }
        }
    }
}

fn is_proc_source(source_file: &str, member_name: &str) -> bool {
    let sf = source_file.to_lowercase();
    if sf.ends_with(".prc") || sf.ends_with(".proc") {
        return true;
    }
    !member_name.is_empty() && (sf.contains(".prc") || sf.contains(".proc"))
}

pub fn build_ast_from_normalized(
    lines: &[NormalizedLine],
    member_name: &str,
) -> (Option<AstRoot>, Vec<String>) {
    let mut errors = Vec::new();
    let mut parser = JCLParser::new();
    let parse_lines: Vec<(String, String)> = lines
        .iter()
        .map(|ln| (ln.kind.clone(), ln.text.clone()))
        .collect();
    let tree: ParseTree = parser.parse_file(&parse_lines);

    let span_map: HashMap<String, SourceSpan> = lines
        .iter()
        .filter(|ln| ln.kind == "statement" || ln.kind == "instream_start")
        .map(|ln| (ln.text.clone(), ln.span.clone()))
        .collect();

    let span_for = |text: &str, fallback: Option<SourceSpan>| -> SourceSpan {
        span_map
            .get(text)
            .cloned()
            .unwrap_or_else(|| fallback.unwrap_or_else(|| SourceSpan::new("", 0, 0, text)))
    };

    let mut root: Option<AstRoot> = None;
    let mut inside_proc = false;
    let mut concat_counter: u32 = 0;
    let mut last_dd: Option<DDNode> = None;

    let source_file = lines
        .first()
        .map(|l| l.span.source_file.as_str())
        .unwrap_or("");
    let assume_proc = is_proc_source(source_file, member_name);
    if assume_proc {
        let proc_name = if member_name.is_empty() {
            "PROC".to_string()
        } else {
            member_name.to_uppercase()
        };
        let span = lines
            .iter()
            .find(|l| l.kind == "statement")
            .map(|l| l.span.clone())
            .unwrap_or_else(|| SourceSpan::new(source_file, 1, 0, ""));
        inside_proc = true;
        root = Some(AstRoot::Proc(ProcNode::new(proc_name, vec![], span)));
    }

    for item in &tree.statements {
        match item {
            ParseItem::Instream(block) => {
                let stmt = &block.marker;
                let sp = span_for(&stmt.raw, None);
                if stmt.operation.to_uppercase() == "DD" {
                    let dd_name = stmt.name.as_deref().unwrap_or("DD");
                    let params: Vec<ParameterNode> = stmt
                        .parameters
                        .iter()
                        .map(|p| param_node(p, sp.clone()))
                        .collect();
                    let mut dd = DDNode::new(dd_name, params, sp.clone());
                    extract_dd_fields(&mut dd);
                    if dd_name.to_uppercase() == "DD" {
                        if let Some(ref prev) = last_dd {
                            dd.concat_group = prev.concat_group;
                        }
                    } else {
                        concat_counter += 1;
                        dd.concat_group = concat_counter;
                    }
                    last_dd = Some(dd.clone());
                    push_dd(&mut root, inside_proc, dd);
                    attach_instream(
                        &mut root,
                        inside_proc,
                        block.data_lines.clone(),
                        span_for(&stmt.raw, None),
                    );
                }
            }
            ParseItem::Statement(stmt) => {
                let sp = span_for(&stmt.raw, None);
                let params: Vec<ParameterNode> = stmt
                    .parameters
                    .iter()
                    .map(|p| param_node(p, sp.clone()))
                    .collect();
                let op = stmt.operation.to_uppercase();

                match op.as_str() {
                    "PROC" => {
                        let mut proc = ProcNode::new(
                            stmt.name.as_deref().unwrap_or("PROC"),
                            params,
                            sp,
                        );
                        extract_proc_defaults(&mut proc);
                        inside_proc = true;
                        match &mut root {
                            Some(AstRoot::Proc(existing)) => {
                                existing.name = proc.name;
                                existing.parameters = proc.parameters;
                                existing.defaults = proc.defaults;
                                existing.span = proc.span;
                                existing.symbolics = proc.symbolics;
                            }
                            None => root = Some(AstRoot::Proc(proc)),
                            _ => {}
                        }
                    }
                    "PEND" => {
                        inside_proc = false;
                    }
                    "JOB" => {
                        let mut job = JobNode::new(
                            stmt.name.as_deref().unwrap_or("JOB"),
                            params,
                            sp,
                        );
                        extract_job_fields(&mut job);
                        root = Some(AstRoot::Job(job));
                        inside_proc = false;
                    }
                    op if CONTROL_OPS.contains(&op) => {
                        let ctrl = ControlStatementNode {
                            operation: op.to_string(),
                            parameters: params,
                            span: sp,
                        };
                        if let Some(AstRoot::Job(ref mut job)) = root {
                            if op == "JCLLIB" {
                                for p in &ctrl.parameters {
                                    if p.name.as_deref().map(|n| n.to_uppercase()) == Some("ORDER".to_string()) {
                                        job.jcllib.push(p.value.clone());
                                    }
                                }
                            } else if op == "SET" {
                                for p in &ctrl.parameters {
                                    if let Some(ref name) = p.name {
                                        job.set_vars.insert(name.to_uppercase(), p.value.clone());
                                    }
                                }
                            }
                            job.control_statements.push(ctrl);
                        }
                    }
                    "EXEC" => {
                        let mut exec_node = ExecNode::new(
                            stmt.name.as_deref().unwrap_or("STEP"),
                            params,
                            sp.clone(),
                        );
                        extract_exec_fields(&mut exec_node);
                        let original_proc = exec_node.proc.clone();
                        let step = StepNode {
                            name: exec_node.name.clone(),
                            exec_node,
                            span: sp,
                            original_proc,
                            expanded: false,
                        };
                        last_dd = None;
                        concat_counter = 0;
                        push_step(&mut root, inside_proc, step);
                    }
                    "DD" => {
                        let mut dd = DDNode::new(
                            stmt.name.as_deref().unwrap_or("DD"),
                            params,
                            sp,
                        );
                        extract_dd_fields(&mut dd);
                        if stmt.name.is_none() {
                            if let Some(ref prev) = last_dd {
                                dd.concat_group = prev.concat_group;
                            }
                        } else {
                            concat_counter += 1;
                            dd.concat_group = concat_counter;
                        }
                        last_dd = Some(dd.clone());
                        push_dd(&mut root, inside_proc, dd);
                    }
                    _ => {}
                }
            }
        }
    }

    if let Some(AstRoot::Job(ref mut job)) = root {
        for c in &tree.comments {
            job.comments.push(CommentNode {
                text: c.clone(),
                span: SourceSpan::new("", 0, 0, c),
            });
        }
    } else if root.is_none() {
        errors.push("No JOB or PROC statement found".to_string());
    } else if let Some(AstRoot::Proc(proc)) = &root {
        if proc.steps.is_empty() {
            errors.push("PROC contains no EXEC steps".to_string());
        }
    }

    (root, errors)
}

#[derive(Debug, Clone)]
pub enum AstRoot {
    Job(JobNode),
    Proc(ProcNode),
}

pub fn parse_jcl_source(
    content: &str,
    source_file: &str,
    member_name: &str,
    include_catalog: Option<&crate::include_catalog::IncludeCatalog>,
) -> (Option<AstRoot>, Vec<String>) {
    use std::collections::HashSet;

    let lines = normalize_source(content, source_file, member_name);
    let lines = if let Some(cat) = include_catalog {
        if !cat.is_empty() {
            crate::include_expander::expand_includes(lines, cat, 8, 0, &HashSet::new())
        } else {
            lines
        }
    } else {
        lines
    };
    build_ast_from_normalized(&lines, member_name)
}
