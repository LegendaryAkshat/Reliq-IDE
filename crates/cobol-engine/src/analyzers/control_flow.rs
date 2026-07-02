//! COBOL control-flow rules — PERFORM, GO TO, THRU, fall-through.

use std::collections::HashSet;

use crate::models::ast::{ParagraphNode, ProgramNode};

const CICS_TERMINAL: &[&str] = &["RETURN", "XCTL", "ABEND"];

pub fn collect_thru_endpoints(program: &ProgramNode) -> HashSet<String> {
    let mut endpoints = HashSet::new();
    for para in &program.paragraphs {
        for perf in &para.performs {
            if perf.thru.is_some() && !perf.is_goto {
                endpoints.insert(perf.thru.as_ref().unwrap().to_uppercase());
            }
        }
    }
    endpoints
}

pub fn paragraph_index(program: &ProgramNode) -> std::collections::HashMap<String, usize> {
    program
        .paragraphs
        .iter()
        .enumerate()
        .map(|(i, p)| (p.name.to_uppercase(), i))
        .collect()
}

pub fn expand_thru_range(
    paragraphs: &[ParagraphNode],
    para_index: &std::collections::HashMap<String, usize>,
    target: &str,
    thru: &str,
) -> Vec<String> {
    let t_idx = para_index.get(&target.to_uppercase()).copied().unwrap_or(usize::MAX);
    let e_idx = para_index.get(&thru.to_uppercase()).copied().unwrap_or(usize::MAX);
    if t_idx == usize::MAX || e_idx == usize::MAX {
        return if target.is_empty() {
            vec![]
        } else {
            vec![target.to_string()]
        };
    }
    let lo = t_idx.min(e_idx);
    let hi = t_idx.max(e_idx);
    paragraphs[lo..=hi].iter().map(|p| p.name.clone()).collect()
}

fn last_control_line(para: &ParagraphNode) -> usize {
    let mut lines = Vec::new();
    for g in &para.gotos {
        lines.push(g.span.line);
    }
    for p in &para.performs {
        if !p.is_goto {
            lines.push(p.span.line);
        }
    }
    for lp in &para.loops {
        lines.push(lp.span.line);
    }
    for ex in &para.exec_blocks {
        if ex.kind == "CICS" {
            let cmd = ex.command.as_deref().unwrap_or("").to_uppercase();
            if CICS_TERMINAL.contains(&cmd.as_str()) {
                lines.push(ex.span.line);
            } else if ex.command.is_none() {
                let up = ex.text.to_uppercase();
                if up.contains(" RETURN") || up.contains(" XCTL") || up.contains(" ABEND") {
                    lines.push(ex.span.line);
                }
            }
        }
    }
    lines.into_iter().max().unwrap_or(0)
}

pub fn paragraph_blocks_fallthrough(para: &ParagraphNode, thru_endpoints: &HashSet<String>) -> bool {
    let name = para.name.to_uppercase();
    if para.stop_run || para.goback {
        return false;
    }
    if thru_endpoints.contains(&name) {
        return false;
    }
    if name.ends_with("-EXIT") || name == "EXIT" {
        return false;
    }
    for ex in &para.exec_blocks {
        let cmd = ex.command.as_deref().unwrap_or("").to_uppercase();
        if ex.kind == "CICS" && CICS_TERMINAL.contains(&cmd.as_str()) {
            return false;
        }
        if ex.kind == "CICS" && ex.command.is_none() {
            let up = ex.text.to_uppercase();
            if up.contains(" RETURN") || up.contains(" XCTL") || up.contains(" ABEND") {
                return false;
            }
        }
    }
    if !para.gotos.is_empty() {
        return false;
    }
    let last_ctrl = last_control_line(para);
    if last_ctrl > 0 {
        let non_goto_ctrl: Vec<usize> = para
            .performs
            .iter()
            .filter(|p| !p.is_goto)
            .map(|p| p.span.line)
            .chain(para.loops.iter().map(|l| l.span.line))
            .collect();
        if let Some(&max_nc) = non_goto_ctrl.iter().max() {
            if max_nc >= last_ctrl
                && !para
                    .performs
                    .iter()
                    .any(|p| !p.is_goto && p.span.line < last_ctrl)
                && para.evaluate_statements.is_empty()
                && para.if_statements.is_empty()
            {
                return false;
            }
        }
    }
    true
}

pub fn compute_falls_through(
    paragraphs: &[ParagraphNode],
    thru_endpoints: &HashSet<String>,
) -> HashSet<String> {
    let mut falls = HashSet::new();
    for i in 0..paragraphs.len().saturating_sub(1) {
        if paragraph_blocks_fallthrough(&paragraphs[i], thru_endpoints) {
            falls.insert(paragraphs[i].name.clone());
        }
    }
    falls
}

pub fn build_thru_sequential_edges(
    program: &ProgramNode,
    hidden: Option<&HashSet<String>>,
) -> Vec<(String, String)> {
    let empty = HashSet::new();
    let hidden = hidden.unwrap_or(&empty);
    let paragraphs = &program.paragraphs;
    let idx = paragraph_index(program);
    let mut seen = HashSet::new();
    let mut edges = Vec::new();

    for para in paragraphs {
        for perf in &para.performs {
            if perf.is_goto || perf.thru.is_none() {
                continue;
            }
            let chain = expand_thru_range(
                paragraphs,
                &idx,
                &perf.target,
                perf.thru.as_ref().unwrap(),
            );
            let visible: Vec<_> = chain.into_iter().filter(|n| !hidden.contains(n)).collect();
            for w in visible.windows(2) {
                let (Some(from), Some(to)) = (w.first(), w.get(1)) else {
                    continue;
                };
                let key = (from.clone(), to.clone());
                if seen.insert(key.clone()) {
                    edges.push(key);
                }
            }
        }
    }
    edges
}

pub fn collect_goto_edges(paragraphs: &[ParagraphNode]) -> Vec<(String, String, usize)> {
    let para_names: HashSet<_> = paragraphs.iter().map(|p| p.name.to_uppercase()).collect();
    let mut edges = Vec::new();
    let mut seen = HashSet::new();
    for para in paragraphs {
        for gt in &para.gotos {
            if !para_names.contains(&gt.target.to_uppercase()) {
                continue;
            }
            let key = (para.name.clone(), gt.target.clone());
            if seen.insert(key) {
                edges.push((para.name.clone(), gt.target.clone(), gt.span.line));
            }
        }
    }
    edges
}

/// Map hidden EXIT/-EXIT targets to the nearest visible paragraph at or before them.
pub fn resolve_visible_paragraph(
    target: &str,
    hidden: &HashSet<String>,
    paragraphs: &[ParagraphNode],
    para_index: &std::collections::HashMap<String, usize>,
) -> Option<String> {
    if !hidden.contains(target) {
        return Some(target.to_string());
    }
    let t_idx = para_index.get(&target.to_uppercase()).copied()?;
    for j in (0..=t_idx).rev() {
        let name = &paragraphs[j].name;
        if !hidden.contains(name) {
            return Some(name.clone());
        }
    }
    None
}

pub fn collect_perform_targets(
    paragraphs: &[ParagraphNode],
    include_goto: bool,
) -> Vec<(&ParagraphNode, &crate::models::ast::PerformTarget)> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for para in paragraphs {
        for perf in &para.performs {
            if perf.is_goto && !include_goto {
                continue;
            }
            let key = (
                para.name.to_uppercase(),
                perf.target.to_uppercase(),
                perf.thru.as_ref().map(|s| s.to_uppercase()),
                perf.condition.as_ref().map(|s| s.to_uppercase()),
            );
            if seen.insert(key) {
                out.push((para, perf));
            }
        }
    }
    out
}
