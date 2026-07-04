//! JCL flow-graph swim-lane layout (ported from jcl_flow_viewer.py).

use std::collections::{HashMap, HashSet};

use reliq_jcl_engine::models::ast::{DDNode, JobNode, ProcNode, StepNode};
use reliq_jcl_engine::models::output::{AnalysisResult, StepSummary};
use serde_json::{Map, Value, json};

use super::classify::{
    classify_dd, edge_label_for_dd_type, is_delete_disposition, normalize_dsn, parse_dsn,
};

// ── Layout constants ────────────────────────────────────────────────────────

pub const NODE_W: i32 = 168;
pub const NODE_H: i32 = 44;
pub const ROW_GAP: i32 = 72;
pub const IO_W: i32 = 168;
pub const SUB_W: i32 = 132;
pub const SECTION_GAP: i32 = 32;
pub const COL_INPUT: i32 = 20;
pub const COL_DB: i32 = COL_INPUT + IO_W + SECTION_GAP;
pub const COL_CONTROL: i32 = COL_DB + SUB_W + SECTION_GAP;
pub const COL_SQL: i32 = COL_CONTROL + SUB_W + SECTION_GAP;
pub const COL_STEP: i32 = COL_SQL + SUB_W + SECTION_GAP;
pub const COL_UTILITY: i32 = COL_STEP + SUB_W + SECTION_GAP;
pub const COL_PROGRAM: i32 = COL_UTILITY + SUB_W + SECTION_GAP;
pub const COL_PSB: i32 = COL_PROGRAM + SUB_W + SECTION_GAP;
pub const COL_OUTPUT: i32 = COL_PSB + SUB_W + SECTION_GAP;
pub const COL_LOG: i32 = COL_OUTPUT + IO_W + SECTION_GAP;
pub const SECTION_TOP: i32 = 36;
pub const STEP_BAND_GAP: i32 = 24;
pub const MIN_BAND_H: i32 = 96;
pub const FEED_ROW_H: i32 = 50;

pub const SECTIONS: &[(&str, i32)] = &[
    ("INPUTS", COL_INPUT),
    ("DB OBJECTS", COL_DB),
    ("CONTROL", COL_CONTROL),
    ("SQL", COL_SQL),
    ("STEP", COL_STEP),
    ("UTILITY", COL_UTILITY),
    ("PROGRAM", COL_PROGRAM),
    ("PSB", COL_PSB),
    ("OUTPUTS", COL_OUTPUT),
    ("LOGS", COL_LOG),
];

pub const COL_X: [i32; 10] = [
    COL_INPUT,
    COL_DB,
    COL_CONTROL,
    COL_SQL,
    COL_STEP,
    COL_UTILITY,
    COL_PROGRAM,
    COL_PSB,
    COL_OUTPUT,
    COL_LOG,
];

pub const SECTION_WIDTHS: [i32; 10] = [
    IO_W, SUB_W, SUB_W, SUB_W, SUB_W, SUB_W, SUB_W, SUB_W, IO_W, SUB_W,
];

pub const GRAPH_WIDTH: i32 = COL_LOG + SUB_W + 40;

const PROC_GROUP_PAD: i32 = 18;
const PROC_GROUP_HEADER: i32 = 30;

static UTILITIES: &[&str] = &[
    "IEBGENER", "IEBCOPY", "IEBPTPCH", "IEBUPDTE", "IEBISAM", "IEFBR14", "IDCAMS", "SORT",
    "ICETOOL", "IKJEFT01", "IKJEFT1A", "HEWL", "IEWL", "AMASPZAP", "ADRDSSU", "DITTO", "DFSRRC00",
];

// ── Segment types ─────────────────────────────────────────────────────────────

#[derive(Debug)]
enum Segment<'a> {
    Step {
        step: &'a StepNode,
        index: usize,
    },
    ProcGroup {
        id: String,
        proc_name: String,
        caller: String,
        steps: Vec<&'a StepNode>,
        expanded_proc: bool,
        spine_in: Option<String>,
    },
}

// ── Graph builder ─────────────────────────────────────────────────────────────

struct LayoutCtx {
    nodes: Vec<Value>,
    edges: Vec<Value>,
    node_index: HashMap<String, Value>,
    seen_edges: HashSet<(String, String, String)>,
    current_proc_group: Option<String>,
}

impl LayoutCtx {
    fn new() -> Self {
        Self {
            nodes: Vec::new(),
            edges: Vec::new(),
            node_index: HashMap::new(),
            seen_edges: HashSet::new(),
            current_proc_group: None,
        }
    }

    fn add_node(&mut self, mut node: Value) {
        let nid = node["id"].as_str().unwrap_or("").to_string();
        if let Some(ref gid) = self.current_proc_group
            && node.get("procGroupId").is_none()
                && let Some(obj) = node.as_object_mut() {
                    obj.insert("procGroupId".into(), json!(gid));
                }
        if !self.node_index.contains_key(&nid) {
            self.node_index.insert(nid.clone(), node.clone());
            self.nodes.push(node);
        }
    }

    fn add_edge(
        &mut self,
        from_id: &str,
        to_id: &str,
        label: &str,
        dashed: bool,
        role: Option<&str>,
    ) {
        let key = (from_id.to_string(), to_id.to_string(), label.to_string());
        if !self.seen_edges.insert(key) {
            return;
        }
        let mut edge = json!({
            "from": from_id,
            "to": to_id,
            "label": label,
            "kind": edge_kind(label),
        });
        if dashed {
            edge["dashed"] = json!(true);
        }
        if let Some(r) = role {
            edge["role"] = json!(r);
        }
        self.edges.push(edge);
    }

    fn stack_feeds(&mut self, feeds: &mut [Value], col_x: i32, band_top: i32, section: usize) {
        let mut y_cursor = band_top + 10;
        let lane_w = SECTION_WIDTHS.get(section).copied().unwrap_or(IO_W);
        for feed in feeds.iter_mut() {
            if let Some(obj) = feed.as_object_mut() {
                obj.insert("x".into(), json!(col_x));
                obj.insert("y".into(), json!(y_cursor));
                obj.insert("w".into(), json!(lane_w));
                obj.insert("section".into(), json!(section));
            }
            self.add_node(feed.clone());
            let h = feed["h"].as_i64().unwrap_or(FEED_ROW_H as i64) as i32;
            y_cursor += h + 8;
        }
    }
}

// ── Public entry ──────────────────────────────────────────────────────────────

fn proc_to_job(proc: &ProcNode) -> JobNode {
    JobNode {
        name: proc.name.clone(),
        parameters: proc.parameters.clone(),
        span: proc.span.clone(),
        steps: proc.steps.clone(),
        job_class: None,
        msgclass: None,
        msglevel: None,
        region: None,
        time_limit: None,
        notify: None,
        accounting: None,
        procs: Vec::new(),
        jcllib: Vec::new(),
        set_vars: HashMap::new(),
        comments: Vec::new(),
        control_statements: Vec::new(),
    }
}

pub fn layout_flow_graph(result: &AnalysisResult) -> (Vec<Value>, Vec<Value>) {
    let mut ctx = LayoutCtx::new();
    let synthetic_job;
    let is_procedure = result.jobs.is_empty() && !result.procs.is_empty();
    let job: &JobNode = if let Some(job) = result.jobs.first() {
        job
    } else if let Some(proc) = result.procs.first() {
        synthetic_job = proc_to_job(proc);
        &synthetic_job
    } else {
        return (ctx.nodes, ctx.edges);
    };

    let summary = result.summaries.first();
    let step_summaries: HashMap<String, &StepSummary> = summary
        .map(|s| s.steps.iter().map(|ss| (ss.step.clone(), ss)).collect())
        .unwrap_or_default();

    let mut y = SECTION_TOP + 28;
    let end_id = format!("End:{}", job.name.to_uppercase());
    let steps = &job.steps;
    let root_id = if is_procedure {
        format!("Proc:{}", job.name.to_uppercase())
    } else {
        format!("Job:{}", job.name.to_uppercase())
    };
    let root_type = if is_procedure { "Proc" } else { "Job" };
    let root_label = if is_procedure {
        format!("PROC {}", job.name)
    } else {
        job.name.clone()
    };

    ctx.add_node(json!({
        "id": root_id,
        "label": root_label,
        "type": root_type,
        "x": COL_STEP,
        "y": y,
        "w": SUB_W,
        "h": NODE_H,
        "line": job.span.line,
        "file": "primary",
        "section": 4,
    }));

    let mut prev_id = root_id.clone();
    y += ROW_GAP;

    let segments = build_layout_segments(steps);

    for segment in &segments {
        match segment {
            Segment::ProcGroup {
                id,
                proc_name: _,
                caller: _,
                steps: group_steps,
                expanded_proc: _,
                spine_in: _,
            } => {
                ctx.current_proc_group = Some(id.clone());
                let mut inner_prev: Option<String> = None;

                for (si, step) in group_steps.iter().enumerate() {
                    let idx = steps
                        .iter()
                        .position(|s| std::ptr::eq(s, *step))
                        .unwrap_or(si);
                    let ss = step_summaries.get(&step.name).copied();
                    inner_prev = layout_one_step(
                        &mut ctx,
                        job,
                        step,
                        idx,
                        ss,
                        &mut y,
                        inner_prev.as_deref(),
                        false,
                    );
                }

                ctx.current_proc_group = None;
                if let Some(ref ip) = inner_prev {
                    prev_id = ip.clone();
                }
            }
            Segment::Step { step, index: idx } => {
                ctx.current_proc_group = None;
                prev_id = layout_one_step(
                    &mut ctx,
                    job,
                    step,
                    *idx,
                    step_summaries.get(&step.name).copied(),
                    &mut y,
                    Some(&prev_id),
                    true,
                )
                .unwrap_or(prev_id);
            }
        }
    }

    ctx.add_node(json!({
        "id": end_id,
        "label": "[END]",
        "type": "End",
        "x": COL_STEP,
        "y": y,
        "w": SUB_W,
        "h": NODE_H,
        "line": job.steps.last().map(|s| s.span.line).unwrap_or(job.span.line),
        "file": "primary",
        "section": 4,
    }));
    ctx.add_edge(&prev_id, &end_id, "COMPLETE", false, Some("spine"));

    finalize_proc_groups(&mut ctx, &segments);
    let node_index = ctx.node_index.clone();
    wire_cross_step_datasets(job, &node_index, &mut ctx);
    wire_dataset_lifecycle(job, &node_index, &mut ctx);
    attach_child_metadata(&mut ctx.nodes, &ctx.edges);

    (ctx.nodes, ctx.edges)
}

/// Drop empty swim lanes and pack x positions for sections that have nodes.
pub fn compact_graph_sections(nodes: &mut [Value]) -> (Vec<Value>, i32) {
    let mut used: Vec<usize> = nodes
        .iter()
        .filter_map(|n| {
            n.get("section")
                .and_then(|s| s.as_u64())
                .map(|u| u as usize)
        })
        .collect();
    used.sort_unstable();
    used.dedup();

    if used.is_empty() {
        return (vec![], 400);
    }

    let mut sections_out = Vec::new();
    let mut sec_x: HashMap<usize, i32> = HashMap::new();
    let mut sec_w: HashMap<usize, i32> = HashMap::new();
    let mut x = 20;

    for &sec_idx in &used {
        let (label, _) = SECTIONS.get(sec_idx).copied().unwrap_or(("?", 0));
        let width = SECTION_WIDTHS.get(sec_idx).copied().unwrap_or(IO_W);
        sec_x.insert(sec_idx, x);
        sec_w.insert(sec_idx, width);
        sections_out.push(json!({ "label": label, "x": x, "w": width }));
        x += width + SECTION_GAP;
    }

    for node in nodes.iter_mut() {
        if let Some(sec) = node
            .get("section")
            .and_then(|s| s.as_u64())
            .map(|u| u as usize)
            && let (Some(&nx), Some(&nw)) = (sec_x.get(&sec), sec_w.get(&sec))
                && let Some(obj) = node.as_object_mut() {
                    obj.insert("x".into(), json!(nx));
                    obj.insert("w".into(), json!(nw));
                }
    }

    (sections_out, x + 40)
}

// ── Step layout ───────────────────────────────────────────────────────────────

fn layout_one_step(
    ctx: &mut LayoutCtx,
    job: &JobNode,
    step: &StepNode,
    idx: usize,
    ss: Option<&StepSummary>,
    y: &mut i32,
    prev_id: Option<&str>,
    spine_from_prev: bool,
) -> Option<String> {
    let step_id = format!("Step:{}.{}", job.name, step.name);
    let cond = step.exec_node.cond.as_deref();
    let step_h = if cond.is_some() { 56 } else { NODE_H };
    let end_id = format!("End:{}", job.name.to_uppercase());
    let skip_target = next_step_target(&job.name, &job.steps, idx, &end_id);

    let (input_feeds, output_feeds) = collect_step_io_feeds(step);
    let launcher = step
        .exec_node
        .pgm
        .as_deref()
        .or(ss.and_then(|s| s.launcher.as_deref()));
    let program = ss.and_then(|s| s.program.as_deref()).or(launcher);
    let proc = step
        .original_proc
        .as_deref()
        .or(step.exec_node.proc.as_deref());

    let mut inputs_by_sec: HashMap<usize, Vec<Value>> = HashMap::new();
    for feed in &input_feeds {
        let sec = feed_input_section(feed);
        inputs_by_sec.entry(sec).or_default().push(feed.clone());
    }
    let mut outputs_by_sec: HashMap<usize, Vec<Value>> = HashMap::new();
    for feed in &output_feeds {
        let sec = feed_output_section(feed);
        outputs_by_sec.entry(sec).or_default().push(feed.clone());
    }

    let lane_counts: Vec<usize> = inputs_by_sec
        .values()
        .chain(outputs_by_sec.values())
        .map(|v| v.len())
        .collect();
    let feed_rows = lane_counts.iter().copied().max().unwrap_or(0).max(1);
    let feed_block_h = feed_rows as i32 * (FEED_ROW_H + 8) + 16;
    let band_h = MIN_BAND_H.max(step_h + 20).max(feed_block_h);
    let band_top = *y;
    let step_y = band_top + (band_h - step_h).max(10) / 2;

    let meta = ss
        .and_then(|s| serde_json::to_value(s).ok())
        .unwrap_or_else(|| json!({}));

    ctx.add_node(json!({
        "id": step_id,
        "label": step.name,
        "type": "Step",
        "x": COL_STEP,
        "y": step_y,
        "w": SUB_W,
        "h": step_h,
        "line": step.span.line,
        "file": "primary",
        "cond": cond_label(cond),
        "meta": meta,
        "section": 4,
        "bandTop": band_top,
        "bandH": band_h,
    }));

    if spine_from_prev {
        if let Some(pid) = prev_id {
            ctx.add_edge(
                pid,
                &step_id,
                &flow_edge_label(idx, cond),
                false,
                Some("spine"),
            );
        }
    } else if let Some(pid) = prev_id {
        ctx.add_edge(
            pid,
            &step_id,
            &flow_edge_label(idx, cond),
            false,
            Some("spine"),
        );
    }

    if cond.is_some() {
        ctx.add_edge(
            &step_id,
            &skip_target,
            &skip_edge_label(cond),
            true,
            Some("skip"),
        );
    }

    let mut utility_id: Option<String> = None;
    let mut program_id: Option<String> = None;
    let mut exec_anchor = step_id.clone();

    if let Some(proc_name) = proc
        && step.exec_node.is_proc_invocation && !step.expanded {
            let proc_id = format!("PROC:{}.{}", step.name, proc_name.to_uppercase());
            ctx.add_node(json!({
                "id": proc_id,
                "label": proc_name,
                "type": "PROC",
                "x": COL_UTILITY,
                "y": step_y,
                "w": SUB_W,
                "h": NODE_H,
                "line": step.span.line,
                "file": "primary",
                "externalKey": proc_name.to_lowercase(),
                "section": 5,
            }));
            ctx.add_edge(&step_id, &proc_id, "INVOKES", false, Some("exec"));
            utility_id = Some(proc_id.clone());
            exec_anchor = proc_id;
        }

    if let Some(launcher_name) = launcher {
        let exec_id = step_exec_id(&step.name, launcher_name);
        if exec_node_type(launcher_name) == "Utility" {
            ctx.add_node(json!({
                "id": exec_id,
                "label": launcher_name,
                "type": "Utility",
                "x": COL_UTILITY,
                "y": step_y,
                "w": SUB_W,
                "h": NODE_H,
                "line": step.span.line,
                "file": "primary",
                "section": 5,
            }));
            ctx.add_edge(
                &step_id,
                &exec_id,
                &exec_edge_label(cond),
                false,
                Some("exec"),
            );
            utility_id = Some(exec_id.clone());
            exec_anchor = exec_id;
        } else {
            ctx.add_node(json!({
                "id": exec_id,
                "label": launcher_name,
                "type": "Program",
                "x": COL_PROGRAM,
                "y": step_y,
                "w": SUB_W,
                "h": NODE_H,
                "line": step.span.line,
                "file": "primary",
                "externalKey": launcher_name.to_lowercase(),
                "section": 6,
            }));
            ctx.add_edge(
                &step_id,
                &exec_id,
                &exec_edge_label(cond),
                false,
                Some("exec"),
            );
            program_id = Some(exec_id.clone());
            exec_anchor = exec_id;
        }

        if let Some(prog) = program
            && prog.to_uppercase() != launcher_name.to_uppercase() {
                let app_id = format!("Exec:{}.{}", step.name, prog.to_uppercase());
                ctx.add_node(json!({
                    "id": app_id,
                    "label": prog,
                    "type": exec_node_type(prog),
                    "x": COL_PROGRAM,
                    "y": step_y,
                    "w": SUB_W,
                    "h": NODE_H,
                    "line": step.span.line,
                    "file": "primary",
                    "externalKey": prog.to_lowercase(),
                    "section": 6,
                }));
                if let Some(ref uid) = utility_id {
                    ctx.add_edge(uid, &app_id, "RUNS", false, Some("runs"));
                } else {
                    ctx.add_edge(&step_id, &app_id, "RUNS", false, Some("runs"));
                }
                program_id = Some(app_id.clone());
                exec_anchor = app_id;
            }
    }

    if let Some(ss) = ss
        && let Some(ref psb) = ss.psb {
            let psb_id = format!("PSB:{}.{}", step.name, psb.to_uppercase());
            ctx.add_node(json!({
                "id": psb_id,
                "label": psb,
                "type": "PSB",
                "x": COL_PSB,
                "y": step_y,
                "w": SUB_W,
                "h": NODE_H,
                "line": step.span.line,
                "file": "primary",
                "externalKey": psb.to_lowercase(),
                "section": 7,
            }));
            let anchor = program_id
                .as_deref()
                .or(utility_id.as_deref())
                .unwrap_or(&step_id);
            ctx.add_edge(anchor, &psb_id, "USES_PSB", false, None);
            exec_anchor = psb_id;
        }

    for (sec, feeds) in inputs_by_sec.iter_mut() {
        let col = COL_X.get(*sec).copied().unwrap_or(COL_INPUT);
        ctx.stack_feeds(feeds, col, band_top, *sec);
    }
    for (sec, feeds) in outputs_by_sec.iter_mut() {
        let col = COL_X.get(*sec).copied().unwrap_or(COL_OUTPUT);
        ctx.stack_feeds(feeds, col, band_top, *sec);
    }

    for feed in &input_feeds {
        let label = feed
            .get("edgeLabel")
            .and_then(|v| v.as_str())
            .unwrap_or("INPUT");
        ctx.add_edge(
            feed["id"].as_str().unwrap_or(""),
            &step_id,
            label,
            false,
            None,
        );
    }
    for feed in &output_feeds {
        let label = feed
            .get("edgeLabel")
            .and_then(|v| v.as_str())
            .unwrap_or("OUTPUT");
        ctx.add_edge(
            &exec_anchor,
            feed["id"].as_str().unwrap_or(""),
            label,
            false,
            None,
        );
    }

    *y = band_top + band_h + STEP_BAND_GAP;
    Some(step_id)
}

// ── Segments ──────────────────────────────────────────────────────────────────

fn build_layout_segments(steps: &[StepNode]) -> Vec<Segment<'_>> {
    let mut segments = Vec::new();
    let mut i = 0;
    while i < steps.len() {
        let step = &steps[i];
        if step.expanded
            && let Some(ref original_proc) = step.original_proc {
                let caller = step
                    .name
                    .rsplit_once('.')
                    .map(|(c, _)| c.to_string())
                    .unwrap_or_else(|| step.name.clone());
                let proc = original_proc.to_uppercase();
                let mut group_steps = Vec::new();
                let prefix = format!("{caller}.");
                while i < steps.len() {
                    let s = &steps[i];
                    if !s.expanded {
                        break;
                    }
                    let s_proc = s.original_proc.as_deref().unwrap_or("").to_uppercase();
                    if s_proc != proc {
                        break;
                    }
                    if !s.name.starts_with(&prefix) {
                        break;
                    }
                    group_steps.push(s);
                    i += 1;
                }
                segments.push(Segment::ProcGroup {
                    id: format!("ProcGroup:{caller}:{proc}"),
                    proc_name: proc,
                    caller: caller.to_string(),
                    steps: group_steps,
                    expanded_proc: true,
                    spine_in: None,
                });
                continue;
            }
        if step.exec_node.is_proc_invocation && step.exec_node.proc.is_some() && !step.expanded {
            let proc = step.exec_node.proc.as_ref().unwrap().to_uppercase();
            segments.push(Segment::ProcGroup {
                id: format!("ProcGroup:{}:{proc}", step.name),
                proc_name: proc,
                caller: step.name.clone(),
                steps: vec![step],
                expanded_proc: false,
                spine_in: None,
            });
            i += 1;
        } else {
            segments.push(Segment::Step { step, index: i });
            i += 1;
        }
    }
    segments
}

fn finalize_proc_groups(ctx: &mut LayoutCtx, segments: &[Segment<'_>]) {
    for segment in segments {
        let Segment::ProcGroup {
            id: gid,
            proc_name: proc,
            caller,
            steps: group_steps,
            ..
        } = segment
        else {
            continue;
        };

        let members: Vec<Value> = ctx
            .nodes
            .iter()
            .filter(|n| n.get("procGroupId").and_then(|v| v.as_str()) == Some(gid.as_str()))
            .cloned()
            .collect();
        if members.is_empty() {
            continue;
        }

        let mut step_nodes: Vec<&Value> = members
            .iter()
            .filter(|n| n.get("type").and_then(|t| t.as_str()) == Some("Step"))
            .collect();
        step_nodes.sort_by_key(|n| n["y"].as_i64().unwrap_or(0));

        let first_step = step_nodes
            .first()
            .and_then(|n| n["id"].as_str())
            .map(str::to_string);
        let last_step = step_nodes
            .last()
            .and_then(|n| n["id"].as_str())
            .map(str::to_string);

        let pad = PROC_GROUP_PAD;
        let header = PROC_GROUP_HEADER;
        let min_x = members
            .iter()
            .map(|n| n["x"].as_i64().unwrap_or(0) as i32)
            .min()
            .unwrap_or(0)
            - pad;
        let max_x = members
            .iter()
            .map(|n| n["x"].as_i64().unwrap_or(0) as i32 + n["w"].as_i64().unwrap_or(0) as i32)
            .max()
            .unwrap_or(0)
            + pad;
        let min_y = members
            .iter()
            .map(|n| {
                n.get("bandTop")
                    .or_else(|| n.get("y"))
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as i32
            })
            .min()
            .unwrap_or(0)
            - pad
            - header;
        let max_y = members
            .iter()
            .map(|n| {
                let top = n
                    .get("bandTop")
                    .or_else(|| n.get("y"))
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as i32;
                let h = n
                    .get("bandH")
                    .or_else(|| n.get("h"))
                    .and_then(|v| v.as_i64())
                    .unwrap_or(NODE_H as i64) as i32;
                top + h
            })
            .max()
            .unwrap_or(0)
            + pad;

        let spine_y = step_nodes
            .first()
            .and_then(|n| n["y"].as_i64())
            .unwrap_or((min_y + header) as i64) as i32;

        let collapsed_y = ctx
            .nodes
            .iter()
            .filter(|n| {
                n.get("type").and_then(|t| t.as_str()) == Some("Step")
                    && n.get("procGroupId").and_then(|v| v.as_str()) != Some(gid.as_str())
                    && n["y"].as_i64().unwrap_or(0) >= (max_y - pad) as i64
            })
            .min_by_key(|n| n["y"].as_i64().unwrap_or(i64::MAX))
            .map(|n| n["y"].as_i64().unwrap_or(0) as i32 - NODE_H - 20)
            .unwrap_or(max_y + 12);

        let step_count = group_steps.len();
        let subtitle = format!(
            "via {caller} · {step_count} step{}",
            if step_count != 1 { "s" } else { "" }
        );

        let child_ids: Vec<String> = members
            .iter()
            .filter_map(|n| n["id"].as_str().map(str::to_string))
            .collect();

        ctx.add_node(json!({
            "id": gid,
            "type": "PROC_GROUP",
            "label": proc,
            "subtitle": subtitle,
            "procName": proc,
            "callerStep": caller,
            "stepCount": step_count,
            "x": COL_STEP,
            "y": spine_y,
            "w": SUB_W,
            "h": NODE_H,
            "boxX": min_x,
            "boxY": min_y,
            "boxW": max_x - min_x,
            "boxH": max_y - min_y,
            "spineY": spine_y,
            "collapsedY": collapsed_y,
            "line": group_steps.first().map(|s| s.span.line).unwrap_or(0),
            "file": "primary",
            "section": 4,
            "externalKey": proc.to_lowercase(),
            "hasChildren": true,
            "childIds": child_ids,
        }));

        let internal_step_ids: HashSet<String> = step_nodes
            .iter()
            .filter_map(|n| n["id"].as_str().map(str::to_string))
            .collect();

        let mut spine_in: Option<String> = None;
        let mut spine_out: Option<String> = None;
        let mut new_edges = Vec::new();

        for edge in &ctx.edges {
            let role = edge.get("role").and_then(|r| r.as_str());
            if role != Some("spine") {
                new_edges.push(edge.clone());
                continue;
            }
            let frm = edge["from"].as_str().unwrap_or("");
            let to = edge["to"].as_str().unwrap_or("");
            if internal_step_ids.contains(to) && !internal_step_ids.contains(frm) {
                spine_in = Some(frm.to_string());
                continue;
            }
            if internal_step_ids.contains(frm) && !internal_step_ids.contains(to) {
                spine_out = Some(to.to_string());
                continue;
            }
            if internal_step_ids.contains(frm) && internal_step_ids.contains(to) {
                continue;
            }
            new_edges.push(edge.clone());
        }

        ctx.edges = new_edges;
        ctx.seen_edges.clear();
        for edge in &ctx.edges {
            let frm = edge["from"].as_str().unwrap_or("").to_string();
            let to = edge["to"].as_str().unwrap_or("").to_string();
            let lbl = edge["label"].as_str().unwrap_or("").to_string();
            ctx.seen_edges.insert((frm, to, lbl));
        }

        if let Some(ref si) = spine_in {
            ctx.add_edge(si, gid, &format!("EXEC {proc}"), false, Some("spine"));
        }
        if let Some(ref so) = spine_out {
            ctx.add_edge(gid, so, "NEXT", false, Some("spine"));
        }
        if let Some(ref fs) = first_step {
            ctx.add_edge(gid, fs, "CONTAINS", false, Some("group"));
        }
        if let (Some(fs), Some(ls)) = (&first_step, &last_step)
            && fs != ls {
                ctx.add_edge(gid, ls, "CONTAINS", false, Some("group"));
            }
    }
}

fn wire_cross_step_datasets(
    job: &JobNode,
    node_index: &HashMap<String, Value>,
    ctx: &mut LayoutCtx,
) {
    let mut pass_outputs: HashMap<String, (String, String)> = HashMap::new();

    for step in &job.steps {
        for dd in &step.exec_node.dds {
            let Some(ref dsn) = dd.dsn else { continue };
            let disp = dd.disposition.as_deref().unwrap_or("").to_uppercase();
            if !disp.contains("PASS") && disp_status(Some(&disp)) != Some("MOD") {
                continue;
            }
            let norm = normalize_dsn(dsn);
            let dd_name = dd.name.to_uppercase();
            let out_id = format!("Output:{}:{dd_name}:{norm}", step.name);
            if node_index.contains_key(&out_id) {
                pass_outputs.insert(norm, (out_id, dd_name));
            }
        }
    }

    for step in &job.steps {
        for dd in &step.exec_node.dds {
            let Some(ref dsn) = dd.dsn else { continue };
            if !matches!(
                disp_status(dd.disposition.as_deref()),
                Some("OLD") | Some("SHR")
            ) {
                continue;
            }
            let norm = normalize_dsn(dsn);
            let Some((producer, _)) = pass_outputs.get(&norm) else {
                continue;
            };
            let dd_name = dd.name.to_uppercase();
            let consumer = format!("Input:{}:{dd_name}:{norm}", step.name);
            let pass_label = format!("PASS ({norm})");
            if node_index.contains_key(&consumer) {
                ctx.add_edge(producer, &consumer, &pass_label, false, Some("spine"));
            } else {
                let step_id = format!("Step:{}.{}", job.name, step.name);
                if node_index.contains_key(&step_id) {
                    ctx.add_edge(producer, &step_id, &pass_label, false, Some("spine"));
                }
            }
        }
    }
}

fn wire_dataset_lifecycle(job: &JobNode, node_index: &HashMap<String, Value>, ctx: &mut LayoutCtx) {
    let step_order: HashMap<String, usize> = job
        .steps
        .iter()
        .enumerate()
        .map(|(i, s)| (s.name.clone(), i))
        .collect();
    let mut by_dsn: HashMap<String, Vec<(usize, String)>> = HashMap::new();

    for nid in node_index.keys() {
        if !nid.starts_with("Output:") {
            continue;
        }
        let parts: Vec<&str> = nid.splitn(4, ':').collect();
        if parts.len() < 4 {
            continue;
        }
        let step_name = parts[1];
        let norm = parts[3];
        if norm.starts_with("&&") {
            continue;
        }
        let order = step_order.get(step_name).copied().unwrap_or(0);
        by_dsn
            .entry(norm.to_string())
            .or_default()
            .push((order, nid.clone()));
    }

    for entries in by_dsn.values_mut() {
        if entries.len() < 2 {
            continue;
        }
        entries.sort_by_key(|(o, _)| *o);
        for i in 0..entries.len() - 1 {
            let from_id = &entries[i].1;
            let to_id = &entries[i + 1].1;
            let from_sub = node_index[from_id]
                .get("subtitle")
                .and_then(|s| s.as_str())
                .unwrap_or("")
                .to_lowercase();
            let to_sub = node_index[to_id]
                .get("subtitle")
                .and_then(|s| s.as_str())
                .unwrap_or("")
                .to_lowercase();
            let label = if from_sub.contains("removed") {
                "recreate"
            } else if from_sub.contains("created empty") && to_sub.contains("members generated") {
                "populate"
            } else if from_sub.contains("created empty") {
                "recreate"
            } else if to_sub.contains("members generated") {
                "populate"
            } else {
                "LIFECYCLE"
            };
            ctx.add_edge(from_id, to_id, label, false, Some("spine"));
        }
    }

    for entries in by_dsn.values() {
        if entries.len() < 2 {
            continue;
        }
        let sorted: Vec<_> = {
            let mut e = entries.clone();
            e.sort_by_key(|(o, _)| *o);
            e
        };
        let define_out = sorted.iter().find(|(_, nid)| {
            node_index[nid]
                .get("subtitle")
                .and_then(|s| s.as_str())
                .unwrap_or("")
                .to_lowercase()
                .contains("created empty")
        });
        let change_out = sorted.iter().find(|(_, nid)| {
            node_index[nid]
                .get("subtitle")
                .and_then(|s| s.as_str())
                .unwrap_or("")
                .to_lowercase()
                .contains("members generated")
        });
        if let (Some((_, d)), Some((_, c))) = (define_out, change_out)
            && d != c {
                ctx.add_edge(d, c, "populate", false, Some("spine"));
            }
    }
}

fn attach_child_metadata(nodes: &mut [Value], edges: &[Value]) {
    let mut child_map: HashMap<String, Vec<String>> = HashMap::new();
    for edge in edges {
        if let (Some(frm), Some(to)) = (edge["from"].as_str(), edge["to"].as_str()) {
            child_map
                .entry(frm.to_string())
                .or_default()
                .push(to.to_string());
        }
    }
    for node in nodes.iter_mut() {
        if let Some(nid) = node["id"].as_str()
            && let Some(kids) = child_map.get(nid)
                && let Some(obj) = node.as_object_mut() {
                    obj.insert("childIds".into(), json!(kids));
                    obj.insert("hasChildren".into(), json!(true));
                }
    }
}

// ── IO feed collection ────────────────────────────────────────────────────────

struct DdGroup<'a> {
    primary: &'a DDNode,
    concat: Vec<&'a DDNode>,
}

fn group_dd_blocks(dds: &[DDNode]) -> Vec<DdGroup<'_>> {
    let mut groups: Vec<DdGroup<'_>> = Vec::new();
    for dd in dds {
        if dd.name.to_uppercase() == "DD"
            && let Some(last) = groups.last_mut() {
                last.concat.push(dd);
                continue;
            }
        groups.push(DdGroup {
            primary: dd,
            concat: Vec::new(),
        });
    }
    groups
}

fn collect_step_io_feeds(step: &StepNode) -> (Vec<Value>, Vec<Value>) {
    let mut inputs: Vec<Value> = Vec::new();
    let mut outputs: Vec<Value> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut instream_done: HashSet<String> = HashSet::new();

    for group in group_dd_blocks(&step.exec_node.dds) {
        let primary = group.primary;
        if primary.name.to_uppercase() == "DD" && primary.dsn.is_none() && group.concat.is_empty() {
            continue;
        }

        let primary_label = if primary.name.to_uppercase() != "DD" {
            primary.name.to_uppercase()
        } else {
            "DD".to_string()
        };

        let mut all_dds: Vec<&DDNode> = vec![primary];
        all_dds.extend(group.concat.iter().copied());

        for dd in all_dds {
            let label = if dd.name.to_uppercase() == "DD" && !std::ptr::eq(dd, primary) {
                format!("{primary_label}+")
            } else {
                dd.name.to_uppercase()
            };

            if dd.dsn.is_some() || dd.is_sysout {
                let Some(side) = side_for_dsn_dd(dd) else {
                    continue;
                };
                let norm = dd
                    .dsn
                    .as_deref()
                    .map(normalize_dsn)
                    .unwrap_or_else(|| label.clone());
                let key = format!("{side}:{label}:{norm}");
                if !seen.insert(key) {
                    continue;
                }
                let gp = if primary.name.to_uppercase() != "DD" {
                    Some(primary.name.as_str())
                } else {
                    None
                };
                let mut feed = build_dsn_feed(&step.name, dd, &label, side, gp);
                if dd.name.to_uppercase() == "SYSPROC" && dd.dsn.is_some() {
                    feed["type"] = json!("Library");
                }
                if side == "input" {
                    inputs.push(feed);
                } else {
                    outputs.push(feed);
                }
            }

            if let Some(ref instream) = dd.instream
                && !instream.lines.is_empty() {
                    let ikey = dd.name.to_uppercase();
                    if !instream_done.insert(ikey.clone()) {
                        continue;
                    }
                    let mut feed = build_instream_feed(&step.name, dd);
                    match ikey.as_str() {
                        "SYSIN" => {
                            feed["type"] = json!("CONTROL_STREAM");
                            feed["label"] = json!("SYSIN");
                            feed["subtitle"] = json!("Replacement Parameters\n(Control Cards)");
                            feed["h"] = json!(56);
                            feed["edgeLabel"] = json!("CONTROL");
                        }
                        "SYSTSIN" => {
                            let preview = instream_preview(&instream.lines, 24);
                            feed["type"] = json!("CONTROL_STREAM");
                            feed["label"] = json!("SYSTSIN");
                            feed["subtitle"] = json!(format!("Control Cards\n{preview}"));
                            feed["h"] = json!(56);
                            feed["edgeLabel"] = json!("CONTROL");
                        }
                        _ => {}
                    }
                    inputs.push(feed);
                }
        }
    }

    append_systsin_synthetic_feeds(&step.name, step, &mut inputs, &mut outputs, &mut seen);
    (inputs, outputs)
}

fn build_dsn_feed(
    step_name: &str,
    dd: &DDNode,
    dd_label: &str,
    side: &str,
    group_primary: Option<&str>,
) -> Value {
    let norm = dd
        .dsn
        .as_deref()
        .map(normalize_dsn)
        .unwrap_or_else(|| dd_label.to_string());
    let mut node_type = feed_visual_type(dd, None);
    let (label, subtitle, h) = format_dd_feed_labels(dd_label, dd, side);

    if is_delete_disposition(dd.disposition.as_deref()) {
        node_type = "DeleteOperation".to_string();
    } else if dd
        .dsn
        .as_deref()
        .is_some_and(|d| parse_dsn(Some(d)).is_some_and(|i| i.is_gdg))
    {
        node_type = "GDG".to_string();
    }

    if let Some(gp) = group_primary {
        let gp_u = gp.to_uppercase();
        if matches!(gp_u.as_str(), "STEPLIB" | "JOBLIB" | "APFELIB" | "SYSPROC") && dd.dsn.is_some()
        {
            node_type = "Library".to_string();
        }
    }

    let prefix = if side == "input" { "Input" } else { "Output" };
    let mut edge_label = semantic_edge_label(dd, side);
    if let Some(info) = parse_dsn(dd.dsn.as_deref())
        && info.is_temp && side == "input" && disp_status(dd.disposition.as_deref()) == Some("OLD")
        {
            edge_label = "READS (PASS)".to_string();
        }

    let external_key = dd
        .dsn
        .as_deref()
        .and_then(member_from_dsn)
        .map(|m| m.to_lowercase());

    let mut obj = Map::new();
    obj.insert(
        "id".into(),
        json!(format!("{prefix}:{step_name}:{dd_label}:{norm}")),
    );
    obj.insert("label".into(), json!(label));
    obj.insert("type".into(), json!(node_type));
    obj.insert("w".into(), json!(IO_W));
    obj.insert("h".into(), json!(h));
    obj.insert("line".into(), json!(dd.span.line));
    obj.insert("file".into(), json!("primary"));
    obj.insert("subtitle".into(), json!(subtitle));
    obj.insert(
        "tooltip".into(),
        json!(if dd.dsn.is_some() {
            norm.clone()
        } else {
            subtitle.clone()
        }),
    );
    obj.insert("ddName".into(), json!(dd_label));
    if dd.dsn.is_some() {
        obj.insert("dsn".into(), json!(norm));
    }
    if let Some(ek) = external_key {
        obj.insert("externalKey".into(), json!(ek));
    }
    obj.insert("ioSide".into(), json!(side));
    obj.insert("edgeLabel".into(), json!(edge_label));
    Value::Object(obj)
}

fn build_instream_feed(step_name: &str, dd: &DDNode) -> Value {
    let instream = dd.instream.as_ref().unwrap();
    let block_type = instream_block_type(&dd.name, &instream.lines);
    let block_label = instream_block_label(&dd.name, block_type, &instream.lines);
    let preview = instream_preview(&instream.lines, 36);
    let h = if block_type == "SQL" { 56 } else { FEED_ROW_H };
    let tooltip = instream
        .lines
        .iter()
        .take(8)
        .cloned()
        .collect::<Vec<_>>()
        .join("\n");

    json!({
        "id": format!("Input:{}:{}:INSTREAM", step_name, dd.name.to_uppercase()),
        "label": format!("{} / {}", dd.name.to_uppercase(), block_label),
        "type": block_type,
        "w": IO_W,
        "h": h,
        "line": instream.span.line,
        "file": "primary",
        "subtitle": preview,
        "tooltip": tooltip,
        "ioSide": "input",
    })
}

fn append_systsin_synthetic_feeds(
    step_name: &str,
    step: &StepNode,
    inputs: &mut Vec<Value>,
    outputs: &mut Vec<Value>,
    seen: &mut HashSet<String>,
) {
    let (in_dsns, out_dsns) = extract_systsin_io(step);
    let existing_in: HashSet<String> = inputs
        .iter()
        .filter_map(|f| {
            f.get("dsn")
                .or_else(|| f.get("tooltip"))
                .and_then(|v| v.as_str())
                .map(normalize_dsn)
        })
        .collect();

    for dsn in in_dsns {
        let norm = normalize_dsn(&dsn);
        if existing_in.contains(&norm) {
            continue;
        }
        let key = format!("input:SYSTSIN:{norm}");
        if !seen.insert(key) {
            continue;
        }
        let tail = parse_dsn(Some(&dsn))
            .map(|i| {
                i.base_name
                    .rsplit('.')
                    .next()
                    .unwrap_or(&i.base_name)
                    .chars()
                    .take(12)
                    .collect::<String>()
            })
            .unwrap_or_else(|| norm.clone());
        inputs.push(json!({
            "id": format!("Input:{step_name}:SYSTSIN:{norm}"),
            "label": tail,
            "type": "Library",
            "w": IO_W,
            "h": 56,
            "line": step.span.line,
            "file": "primary",
            "subtitle": format!("DSN: {norm}\n(via REXXCHG)"),
            "tooltip": norm,
            "dsn": norm,
            "ioSide": "input",
            "edgeLabel": "READS",
        }));
    }

    for dsn in out_dsns {
        let norm = normalize_dsn(&dsn);
        let key = format!("output:SYSTSIN:{norm}");
        if !seen.insert(key) {
            continue;
        }
        let tail = parse_dsn(Some(&dsn))
            .map(|i| {
                i.base_name
                    .rsplit('.')
                    .next()
                    .unwrap_or(&i.base_name)
                    .chars()
                    .take(12)
                    .collect::<String>()
            })
            .unwrap_or_else(|| norm.clone());
        outputs.push(json!({
            "id": format!("Output:{step_name}:SYSTSIN:{norm}"),
            "label": tail,
            "type": "Dataset",
            "w": IO_W,
            "h": 56,
            "line": step.span.line,
            "file": "primary",
            "subtitle": format!("DSN: {norm}\nState: Members generated"),
            "tooltip": norm,
            "dsn": norm,
            "ioSide": "output",
            "edgeLabel": "PRODUCES",
        }));
    }
}

fn extract_systsin_io(step: &StepNode) -> (Vec<String>, Vec<String>) {
    let mut inputs = Vec::new();
    let mut outputs = Vec::new();
    for dd in &step.exec_node.dds {
        if dd.name.to_uppercase() != "SYSTSIN" {
            continue;
        }
        let Some(ref instream) = dd.instream else {
            continue;
        };
        let lines: Vec<String> = instream
            .lines
            .iter()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect();
        if lines.is_empty() {
            continue;
        }
        let first_upper = lines[0].to_uppercase();
        let cmd = first_upper
            .trim_start_matches('%')
            .split_whitespace()
            .next()
            .unwrap_or("");
        match cmd {
            "REXXCHG" if lines.len() >= 3 => {
                inputs.push(lines[1].clone());
                outputs.push(lines[2].clone());
            }
            "REXXDIR" => {
                let parts: Vec<&str> = lines[0].split_whitespace().collect();
                if parts.len() >= 2 {
                    inputs.push(parts[1].to_string());
                }
            }
            _ => {}
        }
    }
    (inputs, outputs)
}

// ── Feed section mapping ──────────────────────────────────────────────────────

fn feed_input_section(feed: &Value) -> usize {
    let node_type = feed.get("type").and_then(|t| t.as_str()).unwrap_or("");
    if node_type == "SQL" {
        return 3;
    }
    if matches!(
        node_type,
        "Library" | "Instream" | "LoadLibrary" | "CONTROL_STREAM"
    ) {
        return 2;
    }
    if matches!(node_type, "Db2Table" | "DB2_TABLE" | "GDG" | "DBD") {
        return 1;
    }
    0
}

fn feed_output_section(feed: &Value) -> usize {
    let node_type = feed.get("type").and_then(|t| t.as_str()).unwrap_or("");
    let subtitle = feed
        .get("subtitle")
        .and_then(|t| t.as_str())
        .unwrap_or("")
        .to_uppercase();
    if matches!(
        node_type,
        "DDSysout" | "LogOutput" | "LOG_OUTPUT" | "DeleteOperation" | "DELETE_OPERATION"
    ) {
        return 9;
    }
    if subtitle.contains("DELETE") || subtitle.contains("SYSOUT") {
        return 9;
    }
    8
}

// ── Small helpers ─────────────────────────────────────────────────────────────

fn member_from_dsn(dsn: &str) -> Option<String> {
    let idx = dsn.rfind('(')?;
    if !dsn.ends_with(')') {
        return None;
    }
    Some(dsn[idx + 1..dsn.len() - 1].to_string())
}

fn dataset_kind(dsn: &str) -> &'static str {
    let u = normalize_dsn(dsn);
    if u.contains("LOADLIB") || u.contains("LINKLIB") || u.ends_with(".LOAD") {
        "LoadLibrary"
    } else if u.contains(".DBDLIB") {
        "DBD"
    } else {
        "Dataset"
    }
}

fn exec_node_type(pgm: &str) -> &'static str {
    let u = pgm.trim().to_uppercase();
    if UTILITIES.iter().any(|&name| name == u) {
        "Utility"
    } else {
        "Program"
    }
}

fn cond_label(cond: Option<&str>) -> Option<String> {
    let c = cond?.trim();
    if c.is_empty() {
        return None;
    }
    let wrapped = if c.starts_with('(') {
        c.to_string()
    } else {
        format!("({c})")
    };
    Some(format!("COND={wrapped}"))
}

fn flow_edge_label(idx: usize, _cond: Option<&str>) -> String {
    if idx == 0 {
        "CONTAINS".to_string()
    } else {
        "THEN".to_string()
    }
}

fn exec_edge_label(_cond: Option<&str>) -> String {
    "RUN".to_string()
}

fn skip_edge_label(_cond: Option<&str>) -> String {
    "SKIP".to_string()
}

fn next_step_target(job_name: &str, steps: &[StepNode], idx: usize, end_id: &str) -> String {
    if idx + 1 < steps.len() {
        format!("Step:{}.{}", job_name, steps[idx + 1].name)
    } else {
        end_id.to_string()
    }
}

fn edge_kind(label: &str) -> &'static str {
    let u = label.to_uppercase();
    if matches!(
        u.as_str(),
        "INPUT" | "SQL_SOURCE" | "READS" | "LOADS_LIBRARY"
    ) {
        "input"
    } else if matches!(
        u.as_str(),
        "OUTPUT" | "BACKUP" | "LOG" | "DELETE" | "WRITES" | "RECREATES"
    ) {
        "output"
    } else if u.starts_with("COND") || u == "CONDITION" {
        "exec"
    } else if u == "CONTROL" {
        "lineage"
    } else {
        "exec"
    }
}

fn is_sql_instream(lines: &[String]) -> bool {
    let text = lines.join(" ").to_uppercase();
    [
        "SELECT", "INSERT", "UPDATE", "DELETE", "MERGE", "CALL", "CREATE", "DECLARE", "FROM",
        "WHERE",
    ]
    .iter()
    .any(|kw| text.contains(kw))
}

fn instream_preview(lines: &[String], max_len: usize) -> String {
    for line in lines {
        let stripped = line.trim();
        if !stripped.is_empty() {
            if stripped.len() > max_len {
                return format!("{}...", &stripped[..max_len]);
            }
            return stripped.to_string();
        }
    }
    "(empty)".to_string()
}

fn sql_table_hint(lines: &[String]) -> Option<String> {
    let text = lines.join(" ");
    let upper = text.to_uppercase();
    let idx = upper.find("FROM ")?;
    let rest = &text[idx + 5..];
    let token: String = rest
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '.')
        .collect();
    if token.is_empty() { None } else { Some(token) }
}

fn instream_block_type(_dd_name: &str, lines: &[String]) -> &'static str {
    if is_sql_instream(lines) {
        "SQL"
    } else {
        "Instream"
    }
}

fn instream_block_label(dd_name: &str, block_type: &str, lines: &[String]) -> String {
    if block_type == "SQL" {
        sql_table_hint(lines).unwrap_or_else(|| dd_name.to_uppercase())
    } else {
        let preview = instream_preview(lines, 22);
        if preview == "(empty)" {
            dd_name.to_uppercase()
        } else {
            preview
        }
    }
}

fn dd_visual_type(dd: &DDNode) -> &'static str {
    if dd.is_dummy {
        "DDDummy"
    } else if dd.is_sysout {
        "DDSysout"
    } else if dd.instream.is_some() {
        "DDInstream"
    } else if dd.dsn.is_some() {
        "DDDataset"
    } else {
        "DD"
    }
}

fn step_exec_id(step_name: &str, pgm: &str) -> String {
    format!("Exec:{}.{}", step_name, pgm.trim().to_uppercase())
}

fn io_side_for_dd(dd: &DDNode) -> Option<&'static str> {
    if dd.is_sysout {
        return Some("output");
    }
    if dd.is_dummy {
        return None;
    }
    let disp = dd.disposition.as_deref().unwrap_or("").to_uppercase();
    if disp.contains("DELETE") {
        return Some("output");
    }
    if let Some(ref dsn) = dd.dsn {
        if dataset_kind(dsn) == "LoadLibrary"
            || matches!(dd.name.to_uppercase().as_str(), "STEPLIB" | "JOBLIB")
        {
            return Some("input");
        }
        if disp.contains("SHR") || disp.contains("OLD") {
            return Some("input");
        }
        if disp.contains("NEW")
            || disp.contains("MOD")
            || disp.contains("CATLG")
            || disp.contains("PASS")
        {
            return Some("output");
        }
    }
    None
}

fn side_for_dsn_dd(dd: &DDNode) -> Option<&'static str> {
    if dd.is_sysout {
        return Some("output");
    }
    if dd.is_dummy || dd.dsn.is_none() {
        return None;
    }
    match disp_status(dd.disposition.as_deref()) {
        Some("OLD") | Some("SHR") => Some("input"),
        _ if is_delete_disposition(dd.disposition.as_deref()) => Some("output"),
        _ => io_side_for_dd(dd),
    }
}

fn disp_status(disp: Option<&str>) -> Option<&str> {
    let disp = disp?;
    let parts: Vec<&str> = disp
        .trim()
        .trim_matches(|c| c == '(' || c == ')')
        .split(',')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();
    parts.first().copied()
}

fn feed_visual_type(dd: &DDNode, block_type: Option<&str>) -> String {
    if let Some(bt) = block_type {
        return bt.to_string();
    }
    if is_delete_disposition(dd.disposition.as_deref()) {
        return "DeleteOperation".to_string();
    }
    if let Some(ref dsn) = dd.dsn
        && parse_dsn(Some(dsn)).is_some_and(|i| i.is_gdg) {
            return "GDG".to_string();
        }
    if dd.is_sysout {
        return "LogOutput".to_string();
    }
    if let Some(ref dsn) = dd.dsn {
        let name_u = dd.name.to_uppercase();
        if matches!(name_u.as_str(), "STEPLIB" | "JOBLIB" | "APFELIB")
            || dataset_kind(dsn) == "LoadLibrary"
        {
            return "Library".to_string();
        }
        return dataset_kind(dsn).to_string();
    }
    dd_visual_type(dd).to_string()
}

fn semantic_edge_label(dd: &DDNode, _side: &str) -> String {
    let dd_type = classify_dd(dd, None);
    if is_delete_disposition(dd.disposition.as_deref()) {
        return "DELETE".to_string();
    }
    edge_label_for_dd_type(dd_type).to_string()
}

fn format_dd_feed_labels(dd_label: &str, dd: &DDNode, side: &str) -> (String, String, i32) {
    let norm = dd
        .dsn
        .as_deref()
        .map(normalize_dsn)
        .unwrap_or_else(|| dd_label.to_string());
    let label = dd_label.to_string();
    let mut lines: Vec<String> = Vec::new();
    let info = parse_dsn(dd.dsn.as_deref());

    if info.as_ref().is_some_and(|i| i.is_temp) {
        lines.push(format!("DSN: {norm} (temp)"));
    } else {
        lines.push(format!("DSN: {norm}"));
    }

    let disp = dd.disposition.as_deref().unwrap_or("").to_uppercase();
    let raw_parts: Vec<&str> = disp
        .trim()
        .trim_matches(|c| c == '(' || c == ')')
        .split(',')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();

    if side == "output" && is_delete_disposition(dd.disposition.as_deref()) {
        lines.push("State: Removed".to_string());
    } else if side == "output"
        && raw_parts.contains(&"CATLG")
        && raw_parts.first().is_none_or(|p| p.is_empty())
    {
        lines.push("State: Created empty".to_string());
    } else if side == "output" && info.as_ref().is_some_and(|i| i.is_temp) && disp.contains("PASS")
    {
        lines.push("PASS → CHANGE".to_string());
    } else if side == "input"
        && info.as_ref().is_some_and(|i| i.is_temp)
        && disp_status(dd.disposition.as_deref()) == Some("OLD")
    {
        lines.push("from DIR (PASS)".to_string());
    }

    let subtitle = lines.join("\n");
    let mut h = FEED_ROW_H + 16 * (lines.len().saturating_sub(1) as i32);
    if norm.len() > 28 {
        h = h.max(56);
    }
    (label, subtitle, h)
}
