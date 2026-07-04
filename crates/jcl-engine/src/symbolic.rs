//! Symbolic parameter resolution for JCL PROC expansion.

use std::collections::HashMap;

use crate::models::ast::{DDNode, JobNode, ParameterNode, ProcNode, StepNode};

const SYSTEM_SYMBOLICS: &[(&str, &str)] = &[
    ("SYSUID", "SYSUID"),
    ("SYSPROG", "SYSPROG"),
    ("SYSJOB", "SYSJOB"),
    ("SYSNAME", "SYSNAME"),
    ("SYSSCP", "SYSSCP"),
];

fn resolve_text(
    text: &str,
    context: &HashMap<String, String>,
) -> (String, HashMap<String, (String, String)>) {
    let mut resolutions = HashMap::new();
    if !text.contains('&') {
        return (text.to_string(), resolutions);
    }

    let mut result = text.to_string();
    let mut i = 0;
    while i < result.len() {
        if result.as_bytes()[i] != b'&' {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        while j < result.len() {
            let c = result.as_bytes()[j];
            if c.is_ascii_alphanumeric() || c == b'@' || c == b'#' || c == b'$' {
                j += 1;
            } else {
                break;
            }
        }
        let sym = result[i + 1..j].to_uppercase();
        if sym.is_empty() {
            i += 1;
            continue;
        }
        let (val, src) = if let Some(v) = context.get(&sym) {
            (v.clone(), format!("override:{sym}"))
        } else if let Some((_, v)) = SYSTEM_SYMBOLICS.iter().find(|(k, _)| *k == sym) {
            (v.to_string(), format!("system:{sym}"))
        } else {
            (format!("&{sym}"), "unresolved".to_string())
        };
        resolutions.insert(sym.clone(), (val.clone(), src));
        result = format!("{}{}{}", &result[..i], val, &result[j..]);
        i += val.len();
        while result.contains("..") {
            result = result.replace("..", ".");
        }
    }
    (result, resolutions)
}

pub fn resolve_parameter(param: &mut ParameterNode, context: &HashMap<String, String>) {
    let (resolved, res_map) = resolve_text(&param.value, context);
    param.resolved_value = Some(resolved.clone());
    if let Some((sym, (_, src))) = res_map.iter().next() {
        param.resolution_source = Some(src.clone());
        param.is_symbolic = true;
        let _ = sym;
    }
}

pub fn build_resolution_context(
    job: Option<&JobNode>,
    proc_defaults: Option<&HashMap<String, String>>,
    overrides: Option<&HashMap<String, String>>,
) -> HashMap<String, String> {
    let mut ctx: HashMap<String, String> = SYSTEM_SYMBOLICS
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    if let Some(job) = job {
        for (k, v) in &job.set_vars {
            ctx.insert(k.to_uppercase(), v.clone());
        }
    }
    if let Some(defaults) = proc_defaults {
        for (k, v) in defaults {
            ctx.insert(k.to_uppercase(), v.clone());
        }
    }
    if let Some(ov) = overrides {
        for (k, v) in ov {
            ctx.insert(k.to_uppercase(), v.clone());
        }
    }
    ctx
}

pub fn resolve_dd_symbolics(dd: &mut DDNode, context: &HashMap<String, String>) {
    for p in &mut dd.parameters {
        resolve_parameter(p, context);
    }
    if let Some(ref dsn) = dd.dsn {
        let (resolved, _) = resolve_text(dsn, context);
        dd.dsn = Some(resolved);
    }
}

pub fn resolve_step_symbolics(
    step: &mut StepNode,
    context: &HashMap<String, String>,
) -> HashMap<String, String> {
    let mut ctx = context.clone();
    for p in &mut step.exec_node.parameters {
        resolve_parameter(p, &ctx);
        if let Some(ref name) = p.name {
            ctx.insert(
                name.to_uppercase(),
                p.resolved_value.clone().unwrap_or_else(|| p.value.clone()),
            );
        }
    }
    for dd in &mut step.exec_node.dds {
        resolve_dd_symbolics(dd, &ctx);
    }
    ctx
}

pub fn resolve_proc_symbolics(proc: &mut ProcNode, job: Option<&JobNode>) {
    let ctx = build_resolution_context(job, Some(&proc.defaults), None);
    let mut ctx = ctx;
    for step in &mut proc.steps {
        ctx = resolve_step_symbolics(step, &ctx);
    }
}

pub fn resolve_context_values(ctx: HashMap<String, String>) -> HashMap<String, String> {
    let mut resolved = ctx;
    let mut changed = true;
    let mut passes = 0;
    while changed && passes < 10 {
        changed = false;
        passes += 1;
        for key in resolved.keys().cloned().collect::<Vec<_>>() {
            let val = resolved[&key].clone();
            let (new_val, _) = resolve_text(&val, &resolved);
            if new_val != val {
                resolved.insert(key, new_val);
                changed = true;
            }
        }
    }
    resolved
}

pub fn resolve_job_symbolics(job: &mut JobNode) {
    let ctx = build_resolution_context(Some(job), None, None);
    let mut ctx = ctx;
    for step in &mut job.steps {
        ctx = resolve_step_symbolics(step, &ctx);
    }
}

pub fn resolve_text_value(text: &str, context: &HashMap<String, String>) -> String {
    resolve_text(text, context).0
}
