//! PROC expansion — inline PROC invocations into concrete steps.

use std::collections::HashMap;

use crate::models::ast::{DDNode, ExecNode, JobNode, ProcNode, StepNode};
use crate::proc_catalog::ProcCatalog;
use crate::symbolic::{
    build_resolution_context, resolve_context_values, resolve_job_symbolics, resolve_step_symbolics,
    resolve_text_value,
};

fn clone_dd(dd: &DDNode) -> DDNode {
    dd.clone()
}

fn clone_exec(exec_node: &ExecNode) -> ExecNode {
    ExecNode {
        dds: exec_node.dds.iter().map(clone_dd).collect(),
        ..exec_node.clone()
    }
}

fn clone_step(step: &StepNode, new_name: Option<&str>) -> StepNode {
    StepNode {
        name: new_name.unwrap_or(&step.name).to_string(),
        exec_node: clone_exec(&step.exec_node),
        span: step.span.clone(),
        original_proc: step.original_proc.clone(),
        expanded: true,
    }
}

pub fn expand_proc_step(step: &StepNode, proc: &ProcNode, job: Option<&JobNode>) -> Vec<StepNode> {
    let mut overrides: HashMap<String, String> = step
        .exec_node
        .proc_params
        .iter()
        .map(|(k, v)| (k.to_uppercase(), v.clone()))
        .collect();

    for p in &step.exec_node.parameters {
        if let Some(ref name) = p.name {
            let key = name.to_uppercase();
            if !matches!(key.as_str(), "PGM" | "PROC" | "PARM" | "REGION" | "COND") {
                overrides.insert(key, p.value.clone());
            }
        }
    }

    let base_ctx = build_resolution_context(job, None, None);
    let resolved_overrides: HashMap<String, String> = overrides
        .iter()
        .map(|(k, v)| (k.clone(), resolve_text_value(v, &base_ctx)))
        .collect();
    let ctx = build_resolution_context(job, Some(&proc.defaults), Some(&resolved_overrides));
    let ctx = resolve_context_values(ctx);

    let mut expanded = Vec::new();
    for proc_step in &proc.steps {
        let new_name = if step.name.is_empty() {
            proc_step.name.clone()
        } else {
            format!("{}.{}", step.name, proc_step.name)
        };
        let mut clone = clone_step(proc_step, Some(&new_name));
        clone.original_proc = Some(proc.name.clone());
        clone.exec_node.expanded_from = Some(proc.name.clone());
        resolve_step_symbolics(&mut clone, &ctx);
        expanded.push(clone);
    }
    expanded
}

pub fn expand_job_procs(job: &mut JobNode, catalog: &ProcCatalog) {
    let steps = std::mem::take(&mut job.steps);
    let mut new_steps = Vec::new();
    for step in steps {
        let proc_name = step
            .exec_node
            .proc
            .clone()
            .or(step.original_proc.clone());
        if let Some(ref pname) = proc_name {
            if step.exec_node.is_proc_invocation {
                if let Some(proc) = catalog.get(pname) {
                    let expanded = expand_proc_step(&step, proc, Some(job));
                    new_steps.extend(expanded);
                    continue;
                }
            }
        }
        let mut s = step;
        resolve_step_symbolics(&mut s, &build_resolution_context(Some(job), None, None));
        new_steps.push(s);
    }
    job.steps = new_steps;
}

pub fn expand_job_procs_or_resolve(job: &mut JobNode, catalog: &ProcCatalog, expand: bool) {
    if expand {
        expand_job_procs(job, catalog);
    } else {
        resolve_job_symbolics(job);
    }
}
