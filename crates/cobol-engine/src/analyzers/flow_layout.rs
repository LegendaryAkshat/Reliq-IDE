//! Flowchart layout hints for COBOL procedure graphs.

use std::collections::{HashMap, HashSet};

use serde_json::{Value, json};

use crate::models::ast::{ParagraphNode, ProgramNode};

use super::control_flow::{collect_thru_endpoints, compute_falls_through, paragraph_index};

#[derive(Debug, Default)]
pub struct FlowLayoutHints {
    pub hidden_paragraphs: HashSet<String>,
    pub thru_endpoints: HashSet<String>,
    pub falls_through: HashSet<String>,
    pub perform_lanes: HashMap<(String, String, Option<String>), i32>,
    pub para_block: HashMap<String, String>,
    pub block_groups: Vec<Value>,
    pub vertical_positions: HashMap<String, (i32, i32)>,
    pub dispatcher: Option<String>,
}

pub fn is_trivial_exit_paragraph(para: &ParagraphNode, thru_endpoints: &HashSet<String>) -> bool {
    let name = para.name.to_uppercase();
    if name == "EXIT" {
        return true;
    }
    if name.ends_with("-EXIT") {
        if para.stop_run || para.goback {
            return false;
        }
        return para.performs.is_empty()
            && para.calls.is_empty()
            && para.io_ops.is_empty()
            && para.exec_blocks.is_empty()
            && para.gotos.is_empty()
            && para.loops.is_empty()
            && para.if_statements.is_empty()
            && para.evaluate_statements.is_empty()
            && para.computes.is_empty()
            && para.arithmetic.is_empty()
            && para.error_handlers.is_empty()
            && para.moves.is_empty();
    }
    if !thru_endpoints.contains(&name) {
        return false;
    }
    if para.stop_run || para.goback {
        return false;
    }
    if !para.performs.is_empty()
        || !para.calls.is_empty()
        || !para.io_ops.is_empty()
        || !para.exec_blocks.is_empty()
        || !para.gotos.is_empty()
        || !para.loops.is_empty()
        || !para.if_statements.is_empty()
        || !para.evaluate_statements.is_empty()
        || !para.computes.is_empty()
        || !para.arithmetic.is_empty()
        || !para.error_handlers.is_empty()
    {
        return false;
    }
    para.moves.is_empty()
}

pub fn assign_perform_lanes(
    performs: &[(&ParagraphNode, &crate::models::ast::PerformTarget)],
    para_order: &HashMap<String, usize>,
) -> HashMap<(String, String, Option<String>), i32> {
    let mut lanes: HashMap<(String, String, Option<String>), i32> = HashMap::new();
    let mut by_source: HashMap<String, Vec<(String, String, usize, String)>> = HashMap::new();

    for (para, perf) in performs {
        let src = para.name.clone();
        let tgt = perf.target.clone();
        let cond = perf.condition.clone().unwrap_or_default();
        let tgt_idx = para_order.get(&tgt).copied().unwrap_or(0);
        by_source
            .entry(src.clone())
            .or_default()
            .push((src, tgt, tgt_idx, cond));
    }

    for items in by_source.values_mut() {
        items.sort_by(|a, b| a.2.cmp(&b.2).then_with(|| a.1.cmp(&b.1)));
        for (lane, (src, tgt, _, cond)) in items.iter().enumerate() {
            lanes.insert((src.clone(), tgt.clone(), None), lane as i32);
            if !cond.is_empty() {
                lanes.insert((src.clone(), tgt.clone(), Some(cond.clone())), lane as i32);
            }
        }
    }

    lanes
}

pub fn perform_lane(
    lanes: &HashMap<(String, String, Option<String>), i32>,
    from: &str,
    to: &str,
    condition: &str,
) -> i32 {
    if !condition.is_empty()
        && let Some(&lane) = lanes.get(&(
            from.to_string(),
            to.to_string(),
            Some(condition.to_string()),
        )) {
            return lane;
        }
    lanes
        .get(&(from.to_string(), to.to_string(), None))
        .copied()
        .unwrap_or(0)
}

fn block_label(target: &str, thru: Option<&str>) -> String {
    for name in [target, thru.unwrap_or("")].iter() {
        let up = name.to_uppercase();
        if up.contains("TRNX") {
            return "TRNXFILE".into();
        }
        if up.contains("XREF") {
            return "XREFFILE".into();
        }
        if up.contains("CUST") {
            return "CUSTFILE".into();
        }
        if up.contains("ACCT") {
            return "ACCTFILE".into();
        }
    }
    let parts: Vec<&str> = target.split('-').collect();
    if parts.len() >= 2 && parts[0].chars().all(|c| c.is_ascii_digit()) {
        return parts[1..].join("-").chars().take(22).collect();
    }
    target.chars().take(22).collect()
}

#[derive(Debug, Clone)]
pub struct PerformBlock {
    pub label: String,
    pub caller: String,
    pub start: String,
    pub end: String,
    pub paragraphs: Vec<String>,
}

pub fn collect_perform_blocks(
    program: &ProgramNode,
    hidden: &HashSet<String>,
) -> (Option<String>, Vec<PerformBlock>) {
    let paragraphs = &program.paragraphs;
    let src_index = paragraph_index(program);
    let mut blocks = Vec::new();
    let mut caller: Option<String> = None;
    let mut seen_ranges = HashSet::new();

    for para in paragraphs {
        let thru_performs: Vec<_> = para
            .performs
            .iter()
            .filter(|p| p.thru.is_some() && !p.is_goto)
            .collect();
        if thru_performs.is_empty() {
            continue;
        }
        if caller.is_none() {
            caller = Some(para.name.clone());
        }
        for perf in thru_performs {
            let thru = perf.thru.as_ref().unwrap();
            let key = (perf.target.to_uppercase(), thru.to_uppercase());
            if !seen_ranges.insert(key) {
                continue;
            }
            let t_idx = src_index
                .get(&perf.target.to_uppercase())
                .copied()
                .unwrap_or(usize::MAX);
            let e_idx = src_index
                .get(&thru.to_uppercase())
                .copied()
                .unwrap_or(usize::MAX);
            if t_idx == usize::MAX || e_idx == usize::MAX {
                continue;
            }
            let (s_idx, end_idx) = if t_idx < e_idx {
                (t_idx, e_idx)
            } else {
                (e_idx, t_idx)
            };
            let visible: Vec<String> = paragraphs[s_idx..=end_idx]
                .iter()
                .filter(|p| !hidden.contains(&p.name))
                .map(|p| p.name.clone())
                .collect();
            if visible.is_empty() {
                continue;
            }
            blocks.push(PerformBlock {
                label: block_label(&perf.target, Some(thru)),
                caller: para.name.clone(),
                start: perf.target.clone(),
                end: thru.clone(),
                paragraphs: visible,
            });
        }
    }

    (caller, blocks)
}

pub fn collect_hidden_paragraphs(
    program: &ProgramNode,
    thru_endpoints: &HashSet<String>,
) -> HashSet<String> {
    let mut hidden = HashSet::new();
    for para in &program.paragraphs {
        if is_trivial_exit_paragraph(para, thru_endpoints) {
            hidden.insert(para.name.clone());
        }
    }
    hidden
}

pub fn classify_paragraph_shape(
    para: &ParagraphNode,
    index: usize,
    dispatcher: Option<&str>,
    block_starts: &HashSet<String>,
) -> &'static str {
    if dispatcher == Some(para.name.as_str()) {
        return "decision";
    }
    if index == 0 {
        return "terminator";
    }
    if para.stop_run {
        return "terminator";
    }
    if para.goback && para.performs.is_empty() && para.evaluate_statements.is_empty() {
        return "terminator";
    }
    let name_up = para.name.to_uppercase();
    if ["9999", "9998", "ABEND", "ERR-"]
        .iter()
        .any(|kw| name_up.contains(kw))
    {
        return "terminator";
    }
    let thru_perfs: Vec<_> = para
        .performs
        .iter()
        .filter(|p| p.thru.is_some() && !p.is_goto)
        .collect();
    if !para.evaluate_statements.is_empty() && thru_perfs.len() >= 2 {
        return "decision";
    }
    if block_starts.contains(&para.name) {
        return "subprocess";
    }
    if !para.io_ops.is_empty() && para.performs.is_empty() && para.evaluate_statements.is_empty() {
        return "io";
    }
    "process"
}

pub fn classify_resource_shape(rtype: &str) -> &'static str {
    match rtype {
        "file" | "db2" => "cylinder",
        "copy" => "document",
        "called" => "subprocess",
        "cics" => "io",
        _ => "process",
    }
}

pub fn collect_block_starts(block_groups: &[Value]) -> HashSet<String> {
    let mut starts = HashSet::new();
    for grp in block_groups {
        if let Some(arr) = grp.get("paragraphs").and_then(|v| v.as_array())
            && let Some(first) = arr.first().and_then(|v| v.as_str()) {
                starts.insert(first.to_string());
            }
    }
    starts
}

pub fn find_dispatcher(program: &ProgramNode) -> Option<String> {
    for para in &program.paragraphs {
        let thru_perfs: Vec<_> = para
            .performs
            .iter()
            .filter(|p| p.thru.is_some() && !p.is_goto)
            .collect();
        if thru_perfs.len() < 2 {
            continue;
        }
        if !para.evaluate_statements.is_empty() {
            return Some(para.name.clone());
        }
        if thru_perfs.iter().any(|p| p.condition.is_some()) {
            return Some(para.name.clone());
        }
    }
    None
}

fn build_thru_block_meta(
    program: &ProgramNode,
    hidden: &HashSet<String>,
) -> (HashMap<String, String>, Vec<Value>) {
    let (_, blocks) = collect_perform_blocks(program, hidden);
    let mut para_block = HashMap::new();
    let mut groups = Vec::new();
    for (i, blk) in blocks.iter().enumerate() {
        let bid = format!("block-{i}");
        for pname in &blk.paragraphs {
            para_block.insert(pname.clone(), bid.clone());
        }
        groups.push(json!({
            "id": bid,
            "label": blk.label,
            "paragraphs": blk.paragraphs,
            "kind": "block",
        }));
    }
    (para_block, groups)
}

pub fn plan_vertical_positions(
    program: &ProgramNode,
    hidden: &HashSet<String>,
    para_block: &HashMap<String, String>,
    para_x: i32,
    para_h: i32,
    row_h: i32,
    block_gap: i32,
    section_gap: i32,
    start_y: i32,
) -> HashMap<String, (i32, i32)> {
    let mut positions: HashMap<String, (i32, i32)> = HashMap::new();
    let mut prev_name: Option<String> = None;
    let mut para_to_section = HashMap::new();
    for sec in &program.sections {
        for p in &sec.paragraphs {
            para_to_section.insert(p.name.clone(), sec.name.clone());
        }
    }

    for para in &program.paragraphs {
        if hidden.contains(&para.name) {
            continue;
        }
        let y = if let Some(ref prev) = prev_name {
            let prev_y = positions[prev].1;
            let prev_bid = para_block.get(prev);
            let cur_bid = para_block.get(&para.name);
            if prev_bid.is_some() && prev_bid == cur_bid {
                prev_y + row_h
            } else {
                let mut y = prev_y + para_h + block_gap;
                let prev_sec = para_to_section.get(prev).map(String::as_str).unwrap_or("");
                let cur_sec = para_to_section
                    .get(&para.name)
                    .map(String::as_str)
                    .unwrap_or("");
                if !cur_sec.is_empty() && !prev_sec.is_empty() && cur_sec != prev_sec {
                    y += section_gap;
                }
                y
            }
        } else {
            start_y
        };
        positions.insert(para.name.clone(), (para_x, y));
        prev_name = Some(para.name.clone());
    }
    positions
}

pub fn build_flow_layout_hints(
    program: &ProgramNode,
    para_h: i32,
    row_h: i32,
    block_gap: i32,
    para_x: i32,
) -> FlowLayoutHints {
    let paragraphs = &program.paragraphs;
    let thru_endpoints = collect_thru_endpoints(program);
    let hidden = collect_hidden_paragraphs(program, &thru_endpoints);
    let falls = compute_falls_through(paragraphs, &thru_endpoints);
    let para_order: HashMap<_, _> = paragraphs
        .iter()
        .enumerate()
        .map(|(i, p)| (p.name.clone(), i))
        .collect();
    let unique_performs = super::control_flow::collect_perform_targets(paragraphs, false);
    let perform_lanes = assign_perform_lanes(&unique_performs, &para_order);
    let (para_block, block_groups) = build_thru_block_meta(program, &hidden);
    let positions = plan_vertical_positions(
        program,
        &hidden,
        &para_block,
        para_x,
        para_h,
        row_h,
        block_gap,
        52,
        55,
    );
    let dispatcher = find_dispatcher(program);
    FlowLayoutHints {
        hidden_paragraphs: hidden,
        thru_endpoints,
        falls_through: falls,
        perform_lanes,
        para_block,
        block_groups,
        vertical_positions: positions,
        dispatcher,
    }
}
