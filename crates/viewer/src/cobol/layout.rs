//! COBOL flowchart layout for viewer graphs — parity with Python `cobol_flow_viewer._layout_cobol_flowchart`.

use std::collections::{HashMap, HashSet};

use reliq_cobol_engine::analyzers::{
    build_flow_layout_hints, build_thru_sequential_edges, classify_paragraph_shape,
    classify_resource_shape, collect_block_starts, collect_goto_edges, collect_perform_targets,
    paragraph_index, perform_lane, resolve_visible_paragraph,
};
use reliq_cobol_engine::copy_catalog::{
    CopyCatalog, collect_copybook_dependencies, collect_copybook_procedure_links, flatten_variables,
};
use reliq_cobol_engine::models::ast::ProgramNode;
use reliq_cobol_engine::output::AnalysisResult;
use serde_json::{Value, json};

// ─── Layout constants (match Python cobol_flow_viewer) ───────────────────────

const BLOCK_GAP: i32 = 60;
const PARA_GAP: i32 = 22;
const PARA_X: i32 = 240;
const PARA_W: i32 = 190;
const PARA_H: i32 = 62;
const ROW_H: i32 = PARA_H + PARA_GAP;
const RES_START_GAP: i32 = 55;
const RES_W: i32 = 120;
const RES_H: i32 = 44;
const RES_ROW_GAP: i32 = 8;
const RES_COL_GAP: i32 = 18;

const COPY_GRID_COLS: usize = 4;
const COPY_MARGIN: i32 = 24;
const COPY_W: i32 = 92;
const COPY_H: i32 = 36;
const COPY_ROW_GAP: i32 = 6;
const COPY_COL_GAP: i32 = 6;
const COPY_PANEL_PAD: i32 = 16;
const COPY_PARA_GAP: i32 = 88;

const SECTION_LABEL_W: i32 = 32;
const SECTION_LABEL_MARGIN: i32 = 8;
const SECTION_LABEL_PROC_GAP: i32 = 16;
const SECTION_LABEL_LANE: i32 = SECTION_LABEL_W + SECTION_LABEL_MARGIN + 8;

const RES_COL_NAMES: [&str; 4] = ["Files", "DB2 Tables", "CICS", "Called"];
const RES_COL_TYPES: [&str; 4] = ["file", "db2", "cics", "called"];
const CANVAS_W: i32 = PARA_X + PARA_W + RES_START_GAP + 3 * (RES_W + RES_COL_GAP) + RES_W + 40;

fn res_col_idx(rtype: &str) -> usize {
    match rtype {
        "file" => 0,
        "db2" => 1,
        "cics" => 2,
        "called" => 3,
        _ => 0,
    }
}

fn initial_res_col_x() -> [i32; 4] {
    [
        PARA_X + PARA_W + RES_START_GAP,
        PARA_X + PARA_W + RES_START_GAP + (RES_W + RES_COL_GAP),
        PARA_X + PARA_W + RES_START_GAP + 2 * (RES_W + RES_COL_GAP),
        PARA_X + PARA_W + RES_START_GAP + 3 * (RES_W + RES_COL_GAP),
    ]
}

fn alloc_corridor_tracks(tracks: &mut Vec<Vec<(f64, f64)>>, y0: f64, y1: f64) -> usize {
    let lo = y0.min(y1) - 10.0;
    let hi = y0.max(y1) + 10.0;
    for (i, intervals) in tracks.iter_mut().enumerate() {
        if intervals.iter().all(|&(a, b)| hi < a || lo > b) {
            intervals.push((lo, hi));
            return i;
        }
    }
    tracks.push(vec![(lo, hi)]);
    tracks.len() - 1
}

fn row_fits(
    col_slots: &HashMap<usize, Vec<(i32, i32, i32, i32)>>,
    col: usize,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) -> bool {
    col_slots.get(&col).is_some_and(|slots| {
        slots
            .iter()
            .all(|&(ox, oy, ow, oh)| x + w <= ox || x >= ox + ow || y + h <= oy || y >= oy + oh)
    })
}

fn claim_row(
    col_slots: &mut HashMap<usize, Vec<(i32, i32, i32, i32)>>,
    col: usize,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) {
    col_slots.entry(col).or_default().push((x, y, w, h));
}

fn assign_edge_corridors(layout: &mut Value) {
    let para_rect: HashMap<String, Value> = layout["para_nodes"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|p| {
                    let name = p["name"].as_str()?;
                    Some((name.to_string(), p.clone()))
                })
                .collect()
        })
        .unwrap_or_default();

    let mut res_rect: HashMap<String, Value> = HashMap::new();
    if let Some(arr) = layout["res_nodes"].as_array() {
        for r in arr {
            if let Some(id) = r["id"].as_str() {
                res_rect.insert(id.to_string(), r.clone());
            }
            if let Some(rid) = r.get("rid").and_then(|v| v.as_str()) {
                res_rect.insert(rid.to_string(), r.clone());
            }
        }
    }

    let gap = layout["corridor_gap"].as_i64().unwrap_or(10) as f64;
    let mut left_tracks: Vec<Vec<(f64, f64)>> = Vec::new();
    let mut right_tracks: Vec<Vec<(f64, f64)>> = Vec::new();

    struct RoutedEdge {
        kind: &'static str,
        idx: usize,
        ya: f64,
        yb: f64,
        side: &'static str,
    }
    let mut all_routed: Vec<RoutedEdge> = Vec::new();

    if let Some(arr) = layout["perform_edges"].as_array() {
        for (idx, e) in arr.iter().enumerate() {
            if e.get("route").and_then(|v| v.as_str()) == Some("bus") {
                continue;
            }
            let from = e["from"].as_str().unwrap_or("");
            let to = e.get("to").and_then(|v| v.as_str()).unwrap_or("");
            let (Some(p), Some(t)) = (para_rect.get(from), para_rect.get(to)) else {
                continue;
            };
            let y0 = p["y"].as_i64().unwrap_or(0) as f64
                + p["h"].as_i64().unwrap_or(PARA_H as i64) as f64;
            let y1 = t["y"].as_i64().unwrap_or(0) as f64;
            all_routed.push(RoutedEdge {
                kind: "perform",
                idx,
                ya: y0,
                yb: y1,
                side: "left",
            });
        }
    }
    if let Some(arr) = layout["goto_edges"].as_array() {
        for (idx, e) in arr.iter().enumerate() {
            let from = e["from"].as_str().unwrap_or("");
            let to = e.get("to").and_then(|v| v.as_str()).unwrap_or("");
            let (Some(p), Some(t)) = (para_rect.get(from), para_rect.get(to)) else {
                continue;
            };
            if from == to {
                continue;
            }
            let y0 = p["y"].as_i64().unwrap_or(0) as f64
                + p["h"].as_i64().unwrap_or(PARA_H as i64) as f64;
            let y1 = t["y"].as_i64().unwrap_or(0) as f64;
            all_routed.push(RoutedEdge {
                kind: "goto",
                idx,
                ya: y0,
                yb: y1,
                side: "left",
            });
        }
    }
    if let Some(arr) = layout["res_edges"].as_array() {
        for (idx, e) in arr.iter().enumerate() {
            let from_para = e["from_para"].as_str().unwrap_or("");
            let rid = e.get("rid").and_then(|v| v.as_str()).unwrap_or("");
            let (Some(p), Some(r)) = (para_rect.get(from_para), res_rect.get(rid)) else {
                continue;
            };
            let y0 = p["y"].as_i64().unwrap_or(0) as f64
                + p["h"].as_i64().unwrap_or(PARA_H as i64) as f64 / 2.0;
            let y1 = r
                .get("cy")
                .and_then(|v| v.as_i64())
                .map(|v| v as f64)
                .unwrap_or_else(|| {
                    r["y"].as_i64().unwrap_or(0) as f64
                        + r["h"].as_i64().unwrap_or(RES_H as i64) as f64 / 2.0
                });
            all_routed.push(RoutedEdge {
                kind: "res",
                idx,
                ya: y0,
                yb: y1,
                side: "right",
            });
        }
    }
    if let Some(arr) = layout["copy_edges"].as_array() {
        for (idx, e) in arr.iter().enumerate() {
            let from_para = e["from_para"].as_str().unwrap_or("");
            let rid = e.get("rid").and_then(|v| v.as_str()).unwrap_or("");
            let (Some(p), Some(r)) = (para_rect.get(from_para), res_rect.get(rid)) else {
                continue;
            };
            let y0 = p["y"].as_i64().unwrap_or(0) as f64
                + p["h"].as_i64().unwrap_or(PARA_H as i64) as f64 / 2.0;
            let y1 = r
                .get("cy")
                .and_then(|v| v.as_i64())
                .map(|v| v as f64)
                .unwrap_or_else(|| {
                    r["y"].as_i64().unwrap_or(0) as f64
                        + r["h"].as_i64().unwrap_or(COPY_H as i64) as f64 / 2.0
                });
            all_routed.push(RoutedEdge {
                kind: "copy",
                idx,
                ya: y0,
                yb: y1,
                side: "left",
            });
        }
    }

    let mut left_sorted: Vec<&RoutedEdge> =
        all_routed.iter().filter(|e| e.side == "left").collect();
    left_sorted.sort_by(|a, b| {
        a.ya.partial_cmp(&b.ya)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.yb.partial_cmp(&b.yb).unwrap_or(std::cmp::Ordering::Equal))
    });
    let mut right_sorted: Vec<&RoutedEdge> =
        all_routed.iter().filter(|e| e.side == "right").collect();
    right_sorted.sort_by(|a, b| {
        a.ya.partial_cmp(&b.ya)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.yb.partial_cmp(&b.yb).unwrap_or(std::cmp::Ordering::Equal))
    });

    let mut corridor_map: HashMap<(String, usize), usize> = HashMap::new();
    for e in left_sorted {
        let c = alloc_corridor_tracks(&mut left_tracks, e.ya, e.yb);
        corridor_map.insert((e.kind.to_string(), e.idx), c);
    }
    for e in right_sorted {
        let c = alloc_corridor_tracks(&mut right_tracks, e.ya, e.yb);
        corridor_map.insert((e.kind.to_string(), e.idx), c);
    }

    if let Some(arr) = layout
        .get_mut("perform_edges")
        .and_then(|v| v.as_array_mut())
    {
        for (idx, e) in arr.iter_mut().enumerate() {
            if e.get("route").and_then(|v| v.as_str()) == Some("bus") {
                continue;
            }
            if let Some(&c) = corridor_map.get(&("perform".to_string(), idx)) {
                e["corridor"] = json!(c);
            }
        }
    }
    if let Some(arr) = layout.get_mut("goto_edges").and_then(|v| v.as_array_mut()) {
        for (idx, e) in arr.iter_mut().enumerate() {
            if let Some(&c) = corridor_map.get(&("goto".to_string(), idx)) {
                e["corridor"] = json!(c);
            }
        }
    }
    if let Some(arr) = layout.get_mut("res_edges").and_then(|v| v.as_array_mut()) {
        for (idx, e) in arr.iter_mut().enumerate() {
            if let Some(&c) = corridor_map.get(&("res".to_string(), idx)) {
                e["corridor"] = json!(c);
            }
        }
    }
    if let Some(arr) = layout.get_mut("copy_edges").and_then(|v| v.as_array_mut()) {
        for (idx, e) in arr.iter_mut().enumerate() {
            if let Some(&c) = corridor_map.get(&("copy".to_string(), idx)) {
                e["corridor"] = json!(c);
            }
        }
    }

    let left_cols = left_tracks.len().max(1);
    let right_cols = right_tracks.len().max(1);
    layout["left_corridor_cols"] = json!(left_cols);
    layout["right_corridor_cols"] = json!(right_cols);
    layout["corridor_cols"] = json!(left_cols);
    layout["gutter_w"] = json!(12 + right_cols as i32 * gap as i32);
}

fn shift_layout_x(layout: &mut Value, dx: i32) {
    if dx == 0 {
        return;
    }
    if let Some(arr) = layout.get_mut("para_nodes").and_then(|v| v.as_array_mut()) {
        for p in arr {
            p["x"] = json!(p["x"].as_i64().unwrap_or(0) + dx as i64);
            p["cx"] = json!(p["cx"].as_i64().unwrap_or(0) + dx as i64);
        }
    }
    layout["para_x"] = json!(layout["para_x"].as_i64().unwrap_or(PARA_X as i64) + dx as i64);
    if let Some(arr) = layout.get_mut("res_nodes").and_then(|v| v.as_array_mut()) {
        for r in arr {
            if r.get("col").and_then(|v| v.as_i64()).unwrap_or(0) >= 0 {
                r["x"] = json!(r["x"].as_i64().unwrap_or(0) + dx as i64);
            }
        }
    }
    if let Some(arr) = layout.get_mut("res_cols").and_then(|v| v.as_array_mut()) {
        for col in arr {
            col["x"] = json!(col["x"].as_i64().unwrap_or(0) + dx as i64);
        }
    }
    if let Some(arr) = layout
        .get_mut("section_labels")
        .and_then(|v| v.as_array_mut())
    {
        for s in arr {
            s["x"] = json!(s.get("x").and_then(|v| v.as_i64()).unwrap_or(5) + dx as i64);
        }
    }
}

fn build_section_labels(layout: &Value, para_to_section: &HashMap<String, String>) -> Vec<Value> {
    let mut bands: HashMap<String, (i32, i32)> = HashMap::new();
    if let Some(arr) = layout["para_nodes"].as_array() {
        for p in arr {
            let name = p["name"].as_str().unwrap_or("");
            let sec = para_to_section.get(name).map(String::as_str).unwrap_or("");
            if sec.is_empty() {
                continue;
            }
            let y0 = p["y"].as_i64().unwrap_or(0) as i32;
            let y1 = y0 + p["h"].as_i64().unwrap_or(PARA_H as i64) as i32;
            bands
                .entry(sec.to_string())
                .and_modify(|(y1_min, y2)| {
                    *y1_min = (*y1_min).min(y0);
                    *y2 = (*y2).max(y1);
                })
                .or_insert((y0, y1));
        }
    }
    if bands.is_empty() {
        return Vec::new();
    }

    let para_x = layout["para_x"].as_i64().unwrap_or(PARA_X as i64) as i32;
    let (sx, sw) = if let Some(cp) = layout.get("copy_panel") {
        let corridor_left =
            cp["x"].as_i64().unwrap_or(0) as i32 + cp["w"].as_i64().unwrap_or(0) as i32;
        let sx = corridor_left + SECTION_LABEL_MARGIN;
        let sw = SECTION_LABEL_W.min((20).max(para_x - SECTION_LABEL_PROC_GAP - sx));
        (sx, sw)
    } else {
        let sx = (5).max(para_x - SECTION_LABEL_W - SECTION_LABEL_PROC_GAP);
        (sx, SECTION_LABEL_W)
    };

    let mut out: Vec<Value> = bands
        .into_iter()
        .map(|(name, (y1, y2))| json!({ "name": name, "x": sx, "w": sw, "y1": y1, "y2": y2 }))
        .collect();
    out.sort_by_key(|b| b["y1"].as_i64().unwrap_or(0));
    out
}

fn expand_copy_route_gap(layout: &mut Value) {
    if layout.get("copy_panel").is_none() || layout["copy_panel"].is_null() {
        return;
    }
    let gap = layout["corridor_gap"].as_i64().unwrap_or(10) as i32;
    let left_cols = layout["left_corridor_cols"].as_i64().unwrap_or(1) as i32;
    let min_gap = SECTION_LABEL_LANE + 16 + left_cols * gap;
    let current = layout["copy_panel"]
        .get("gapAfter")
        .and_then(|v| v.as_i64())
        .unwrap_or(COPY_PARA_GAP as i64) as i32;
    if min_gap <= current {
        return;
    }
    let extra = min_gap - current;
    layout["copy_panel"]["gapAfter"] = json!(min_gap);
    shift_layout_x(layout, extra);
}

fn place_copybook_panel(layout: &mut Value, program: &ProgramNode, catalog: Option<&CopyCatalog>) {
    let deps = collect_copybook_dependencies(program, catalog, true);
    if deps.is_empty() {
        layout["para_x"] = json!(PARA_X);
        layout["copy_panel"] = json!(null);
        return;
    }

    let ncol = COPY_GRID_COLS;
    let nrow = deps.len().div_ceil(ncol);
    let grid_w = ncol as i32 * COPY_W + (ncol.saturating_sub(1) as i32) * COPY_COL_GAP;
    let grid_h = nrow as i32 * COPY_H + (nrow.saturating_sub(1) as i32) * COPY_ROW_GAP;
    let panel_x = COPY_MARGIN;
    let panel_w = grid_w + 2 * COPY_PANEL_PAD;
    let panel_h = grid_h + 2 * COPY_PANEL_PAD;
    let para_x = panel_x + panel_w + COPY_PARA_GAP;
    let dx = para_x - PARA_X;
    shift_layout_x(layout, dx);

    let copy_y = layout["para_nodes"]
        .as_array()
        .and_then(|a| a.first())
        .and_then(|p| p["y"].as_i64())
        .unwrap_or(55) as i32;
    let content_x = panel_x + COPY_PANEL_PAD;
    let content_y = copy_y + COPY_PANEL_PAD;

    let mut res_nodes = layout["res_nodes"].as_array().cloned().unwrap_or_default();
    for (idx, dep) in deps.iter().enumerate() {
        let gc = idx % ncol;
        let gr = idx / ncol;
        let rx = content_x + gc as i32 * (COPY_W + COPY_COL_GAP);
        let ry = content_y + gr as i32 * (COPY_H + COPY_ROW_GAP);
        let rid = format!("copy:{}", dep.name);
        let tag = if dep.kind == "sql_include" {
            "SQL INC"
        } else {
            ""
        };
        res_nodes.push(json!({
            "id": rid,
            "rid": rid,
            "name": dep.name,
            "type": "copy",
            "col": -1,
            "shape": classify_resource_shape("copy"),
            "x": rx,
            "y": ry,
            "w": COPY_W,
            "h": COPY_H,
            "cy": ry + COPY_H / 2,
            "line": dep.line,
            "panel": true,
            "tag": tag,
        }));
    }
    layout["res_nodes"] = json!(res_nodes);

    layout["copy_panel"] = json!({
        "name": "Copy Books",
        "type": "copy",
        "x": panel_x,
        "y": copy_y,
        "w": panel_w,
        "h": panel_h,
        "count": deps.len(),
        "pad": COPY_PANEL_PAD,
        "gapAfter": COPY_PARA_GAP,
    });
}

fn layout_copy_edges(
    layout: &mut Value,
    program: &ProgramNode,
    hidden_paras: &HashSet<String>,
    entry_para: Option<&str>,
    para_cy: &HashMap<String, i32>,
) {
    layout["copy_edges"] = json!([]);
    if layout.get("copy_panel").is_none() || layout["copy_panel"].is_null() {
        return;
    }

    let panel_copy_ids: HashSet<String> = layout["res_nodes"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter(|r| r.get("type").and_then(|v| v.as_str()) == Some("copy"))
                .filter(|r| r.get("panel").and_then(|v| v.as_bool()).unwrap_or(false))
                .filter_map(|r| r["id"].as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();
    if panel_copy_ids.is_empty() {
        return;
    }

    let links = collect_copybook_procedure_links(program, hidden_paras, entry_para);
    let mut copy_edges = Vec::new();
    for link in links {
        let rid = format!("copy:{}", link.copy_name);
        if !panel_copy_ids.contains(&rid) {
            continue;
        }
        if !para_cy.contains_key(&link.from_para) {
            continue;
        }
        let label = if link.link_kind == "include" {
            "INCLUDE"
        } else {
            "COPY"
        };
        copy_edges.push(json!({
            "from_para": link.from_para,
            "rid": rid,
            "link_kind": link.link_kind,
            "line": link.line,
            "label": label,
        }));
    }
    layout["copy_edges"] = json!(copy_edges);
}

fn vars_to_json(vars: &[(String, String, String)]) -> Vec<Value> {
    vars.iter()
        .map(|(name, level, pic)| json!({ "name": name, "level": level, "pic": pic }))
        .collect()
}

fn copies_to_json(deps: &[reliq_cobol_engine::copy_catalog::CopyDependency]) -> Vec<Value> {
    deps.iter()
        .map(|d| json!({ "name": d.name, "line": d.line, "kind": d.kind }))
        .collect()
}

fn build_division_info(program: &ProgramNode, catalog: Option<&CopyCatalog>) -> Value {
    let ws_vars = vars_to_json(&flatten_variables(&program.working_storage));
    let link_vars = vars_to_json(&flatten_variables(&program.linkage_section));
    let copies = copies_to_json(&collect_copybook_dependencies(program, catalog, true));

    json!({
        "identification": {
            "program_id": program.program_id,
            "type": program.program_type.clone().unwrap_or_default(),
        },
        "environment": {
            "files": program.files.iter().map(|f| json!({
                "name": f.name,
                "assign_to": f.assign_to.clone().unwrap_or_default(),
            })).collect::<Vec<_>>(),
        },
        "data": {
            "working_storage": ws_vars,
            "linkage": link_vars,
            "copies": copies,
        },
        "procedure": {
            "sections": program.sections.iter().map(|s| &s.name).collect::<Vec<_>>(),
        },
    })
}

// ─── Main layout entry point ──────────────────────────────────────────────────

/// Build layout dict consumed by `build_cobol_graph_payload`.
pub fn layout_cobol_flowchart(result: &AnalysisResult, catalog: Option<&CopyCatalog>) -> Value {
    let res_col_x = initial_res_col_x();
    let mut layout = json!({
        "canvas_w": CANVAS_W,
        "canvas_h": 400,
        "para_x": PARA_X,
        "para_w": PARA_W,
        "para_h": PARA_H,
        "res_cols": RES_COL_NAMES.iter().enumerate().map(|(i, n)| json!({
            "name": n,
            "type": RES_COL_TYPES[i],
            "x": res_col_x[i],
            "w": RES_W,
        })).collect::<Vec<_>>(),
        "para_nodes": [],
        "section_labels": [],
        "flow_edges": [],
        "perform_edges": [],
        "goto_edges": [],
        "res_nodes": [],
        "res_edges": [],
        "copy_edges": [],
        "thru_groups": [],
        "division_info": {},
        "program_meta": {},
        "corridor_cols": 8,
        "left_corridor_cols": 8,
        "right_corridor_cols": 1,
        "corridor_gap": 10,
    });

    let program = result.programs.first();
    let copybook = result.copybooks.first().filter(|_| program.is_none());

    if program.is_none() && copybook.is_none() {
        return layout;
    }

    if let Some(cb) = copybook {
        layout["program_meta"] = json!({
            "name": cb.name,
            "type": "COPYBOOK",
        });
        layout["division_info"] = json!({
            "identification": { "program_id": cb.name, "type": "COPYBOOK" },
            "copies": cb.copies.iter().map(|c| json!({ "name": c.name, "line": c.span.line })).collect::<Vec<_>>(),
        });
        layout["canvas_h"] = json!(120);
        return layout;
    }

    let program = program.unwrap();

    if program.paragraphs.is_empty() && result.copybooks.is_empty() {
        return layout;
    }

    layout["program_meta"] = json!({
        "name": program.program_id,
        "type": program.program_type.clone().unwrap_or_else(|| "BATCH".into()),
        "line": program.span.line,
    });
    layout["division_info"] = build_division_info(program, catalog);

    let hints = build_flow_layout_hints(program, PARA_H, ROW_H, BLOCK_GAP, PARA_X);
    let hidden = &hints.hidden_paragraphs;
    let block_starts = collect_block_starts(&hints.block_groups);
    let dispatcher = hints.dispatcher.as_deref();
    let paragraphs = &program.paragraphs;

    let mut para_to_section: HashMap<String, String> = HashMap::new();
    for sec in &program.sections {
        for p in &sec.paragraphs {
            para_to_section.insert(p.name.clone(), sec.name.clone());
        }
    }

    let mut para_nodes = Vec::new();
    let mut para_cy: HashMap<String, i32> = HashMap::new();
    let mut para_order: HashMap<String, usize> = HashMap::new();
    let mut visible_index = 0usize;

    for (i, para) in paragraphs.iter().enumerate() {
        if hidden.contains(&para.name) {
            continue;
        }
        let Some(&(px, py)) = hints.vertical_positions.get(&para.name) else {
            continue;
        };
        let center_y = py + PARA_H / 2;
        para_cy.insert(para.name.clone(), center_y);
        para_order.insert(para.name.clone(), visible_index);

        let sec = para_to_section.get(&para.name).cloned().unwrap_or_default();
        let pname_up = para.name.to_uppercase();
        let mut para_type = "paragraph";
        if visible_index == 0 {
            para_type = "entry";
        } else if para.stop_run || para.goback {
            para_type = "terminal";
        }
        if ["ABEND", "ERR", "INVALID", "9999", "9998"]
            .iter()
            .any(|kw| pname_up.contains(kw))
        {
            para_type = "error";
        }

        let mut tag = "";
        if para.stop_run {
            tag = "STOP RUN";
        } else if para.goback {
            tag = "GOBACK";
        } else if !para.loops.is_empty() {
            tag = "↺ LOOP";
        }

        let shape = classify_paragraph_shape(para, visible_index, dispatcher, &block_starts);
        visible_index += 1;

        para_nodes.push(json!({
            "name": para.name,
            "type": para_type,
            "shape": shape,
            "tag": tag,
            "x": px,
            "y": py,
            "w": PARA_W,
            "h": PARA_H,
            "cx": px + PARA_W / 2,
            "cy": center_y,
            "line": para.span.line,
            "section": sec,
            "index": i,
            "block_id": hints.para_block.get(&para.name),
        }));
    }
    layout["para_nodes"] = json!(para_nodes);

    // Sequential flow edges
    let mut flow_pairs: HashSet<(String, String)> = HashSet::new();
    for pair in build_thru_sequential_edges(program, Some(hidden)) {
        flow_pairs.insert(pair);
    }
    for i in 0..paragraphs.len().saturating_sub(1) {
        let para = &paragraphs[i];
        let nxt = &paragraphs[i + 1];
        if hints.falls_through.contains(&para.name) {
            flow_pairs.insert((para.name.clone(), nxt.name.clone()));
        }
    }

    let mut flow_edges = Vec::new();
    let mut sorted_pairs: Vec<_> = flow_pairs.into_iter().collect();
    sorted_pairs.sort();
    for (a, b) in sorted_pairs {
        if hidden.contains(&a) || hidden.contains(&b) {
            continue;
        }
        if !para_cy.contains_key(&a) || !para_cy.contains_key(&b) {
            continue;
        }
        let pa = layout["para_nodes"]
            .as_array()
            .and_then(|arr| arr.iter().find(|n| n["name"] == a));
        let pb = layout["para_nodes"]
            .as_array()
            .and_then(|arr| arr.iter().find(|n| n["name"] == b));
        if let (Some(pa), Some(pb)) = (pa, pb) {
            flow_edges.push(json!({
                "from": a,
                "to": b,
                "x1": pa["cx"],
                "y1": pa["y"].as_i64().unwrap_or(0) + pa["h"].as_i64().unwrap_or(PARA_H as i64),
                "x2": pb["cx"],
                "y2": pb["y"],
            }));
        }
    }
    layout["flow_edges"] = json!(flow_edges);

    place_copybook_panel(&mut layout, program, catalog);

    // Resource nodes
    struct ResMeta {
        id: String,
        name: String,
        rtype: String,
        col: usize,
        line: usize,
        used_by: Vec<String>,
    }

    let mut all_res: HashMap<String, ResMeta> = HashMap::new();

    for fdef in &program.files {
        let rid = format!("file:{}", fdef.name.to_uppercase());
        let line = fdef
            .span
            .as_ref()
            .map(|s| s.line)
            .unwrap_or(program.span.line);
        all_res.entry(rid.clone()).or_insert_with(|| ResMeta {
            id: rid,
            name: fdef.name.clone(),
            rtype: "file".into(),
            col: res_col_idx("file"),
            line,
            used_by: Vec::new(),
        });
    }

    const IO_SKIP: &[&str] = &["INPUT", "OUTPUT", "I-O", "EXTEND", "THRU", ""];

    for para in paragraphs {
        if hidden.contains(&para.name) {
            continue;
        }
        for block in &para.exec_blocks {
            if block.kind == "SQL" {
                for tbl in &block.tables {
                    let rid = format!("db2:{}", tbl.to_uppercase());
                    all_res.entry(rid.clone()).or_insert_with(|| ResMeta {
                        id: rid.clone(),
                        name: tbl.clone(),
                        rtype: "db2".into(),
                        col: res_col_idx("db2"),
                        line: block.span.line,
                        used_by: Vec::new(),
                    });
                    if let Some(res) = all_res.get_mut(&rid)
                        && !res.used_by.contains(&para.name) {
                            res.used_by.push(para.name.clone());
                        }
                }
            } else if block.kind == "CICS" {
                for res_name in &block.resources {
                    let rid = format!("cics:{}", res_name.to_uppercase());
                    all_res.entry(rid.clone()).or_insert_with(|| ResMeta {
                        id: rid.clone(),
                        name: res_name.clone(),
                        rtype: "cics".into(),
                        col: res_col_idx("cics"),
                        line: block.span.line,
                        used_by: Vec::new(),
                    });
                    if let Some(res) = all_res.get_mut(&rid)
                        && !res.used_by.contains(&para.name) {
                            res.used_by.push(para.name.clone());
                        }
                }
            }
        }
        for io in &para.io_ops {
            let fname = io.file_name.trim().to_uppercase();
            if IO_SKIP.contains(&fname.as_str()) {
                continue;
            }
            let rid = format!("file:{fname}");
            all_res.entry(rid.clone()).or_insert_with(|| ResMeta {
                id: rid.clone(),
                name: io.file_name.trim().to_string(),
                rtype: "file".into(),
                col: res_col_idx("file"),
                line: io.span.line,
                used_by: Vec::new(),
            });
            if let Some(res) = all_res.get_mut(&rid)
                && !res.used_by.contains(&para.name) {
                    res.used_by.push(para.name.clone());
                }
        }
        for call in &para.calls {
            let rid = format!("call:{}", call.program.to_uppercase());
            all_res.entry(rid.clone()).or_insert_with(|| ResMeta {
                id: rid.clone(),
                name: call.program.clone(),
                rtype: "called".into(),
                col: res_col_idx("called"),
                line: call.span.line,
                used_by: Vec::new(),
            });
            if let Some(res) = all_res.get_mut(&rid)
                && !res.used_by.contains(&para.name) {
                    res.used_by.push(para.name.clone());
                }
        }
    }

    let res_first_use_idx = |rid: &str| -> i32 {
        all_res
            .get(rid)
            .and_then(|r| r.used_by.first())
            .and_then(|n| para_order.get(n).copied())
            .map(|i| i as i32)
            .unwrap_or(
                if all_res
                    .get(rid)
                    .map(|r| r.used_by.is_empty())
                    .unwrap_or(true)
                {
                    -1
                } else {
                    9999
                },
            )
    };

    // Edge specs
    let mut edge_specs: Vec<(String, String, String)> = Vec::new();
    let mut seen_edge_specs: HashSet<(String, String)> = HashSet::new();
    let mut push_edge = |pname: &str, rid: &str, etype: &str| {
        let key = (pname.to_string(), rid.to_string());
        if !seen_edge_specs.insert(key) {
            return;
        }
        edge_specs.push((pname.to_string(), rid.to_string(), etype.to_string()));
    };

    for para in paragraphs {
        if hidden.contains(&para.name) {
            continue;
        }
        for block in &para.exec_blocks {
            if block.kind == "SQL" {
                for tbl in &block.tables {
                    push_edge(&para.name, &format!("db2:{}", tbl.to_uppercase()), "db2");
                }
            } else if block.kind == "CICS" {
                for res_name in &block.resources {
                    push_edge(
                        &para.name,
                        &format!("cics:{}", res_name.to_uppercase()),
                        "cics",
                    );
                }
            }
        }
        for io in &para.io_ops {
            let fname = io.file_name.trim().to_uppercase();
            if !IO_SKIP.contains(&fname.as_str()) {
                push_edge(&para.name, &format!("file:{fname}"), "file");
            }
        }
        for call in &para.calls {
            push_edge(
                &para.name,
                &format!("call:{}", call.program.to_uppercase()),
                "called",
            );
        }
    }

    let mut para_col_edges: HashMap<(String, usize), Vec<(String, String)>> = HashMap::new();
    for (pname, rid, etype) in &edge_specs {
        if !all_res.contains_key(rid) || !para_cy.contains_key(pname) {
            continue;
        }
        let col = all_res[rid].col;
        para_col_edges
            .entry((pname.clone(), col))
            .or_default()
            .push((rid.clone(), etype.clone()));
    }

    let n_perform_down = collect_perform_targets(paragraphs, false)
        .iter()
        .filter(|(para, perf)| {
            para_cy.contains_key(&perf.target)
                && !(dispatcher == Some(para.name.as_str()) && perf.thru.is_some())
        })
        .count();
    let n_routed = edge_specs.len() + n_perform_down;
    let corridor_cols = (16).min((5).max(((n_routed as f64).sqrt().ceil()) as i32));
    let corridor_gap = 10;
    let gutter_w = 12 + corridor_cols * corridor_gap;
    layout["gutter_w"] = json!(gutter_w);
    layout["corridor_cols"] = json!(corridor_cols);
    layout["corridor_gap"] = json!(corridor_gap);

    let para_x = layout["para_x"].as_i64().unwrap_or(PARA_X as i64) as i32;
    let res_col_base =
        |col: usize| -> i32 { para_x + PARA_W + gutter_w + col as i32 * (RES_W + RES_COL_GAP) };

    let mut col_slots: HashMap<usize, Vec<(i32, i32, i32, i32)>> =
        (0..RES_COL_TYPES.len()).map(|i| (i, Vec::new())).collect();
    let mut res_positions: HashMap<String, Value> = HashMap::new();
    let mut res_nodes: Vec<Value> = layout["res_nodes"].as_array().cloned().unwrap_or_default();

    let mut visible_paras: Vec<String> = layout["para_nodes"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|p| p["name"].as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();
    visible_paras.sort_by_key(|n| para_order.get(n).copied().unwrap_or(9999));

    for pname in &visible_paras {
        let Some(&cy) = para_cy.get(pname) else {
            continue;
        };
        let cols_for_para: Vec<usize> = para_col_edges
            .keys()
            .filter(|(pn, _)| pn == pname)
            .map(|(_, c)| *c)
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        let mut cols_for_para = cols_for_para;
        cols_for_para.sort_unstable();

        for col in cols_for_para {
            let items = para_col_edges
                .get(&(pname.clone(), col))
                .cloned()
                .unwrap_or_default();
            if items.is_empty() {
                continue;
            }
            let col_base = res_col_base(col);
            let count = items.len();
            let grid_cols = 1usize;
            let grid_rows = count;
            let stack_h =
                grid_rows as i32 * RES_H + (grid_rows.saturating_sub(1) as i32) * RES_ROW_GAP;
            let stack_w = grid_cols as i32 * RES_W;
            let y_pref = cy - stack_h / 2;
            let mut y = y_pref;
            while !row_fits(&col_slots, col, col_base, y, stack_w, stack_h) {
                y += RES_H + 10;
            }
            claim_row(&mut col_slots, col, col_base, y, stack_w, stack_h);

            for (idx, (rid, _etype)) in items.iter().enumerate() {
                let res = &all_res[rid];
                let instance_id = format!("{rid}@{pname}");
                let gr = idx / grid_cols;
                let rx = col_base;
                let ry = y + gr as i32 * (RES_H + RES_ROW_GAP);
                let node = json!({
                    "id": instance_id,
                    "rid": rid,
                    "name": res.name,
                    "type": res.rtype,
                    "col": res.col,
                    "line": res.line,
                    "from_para": pname,
                    "shape": classify_resource_shape(&res.rtype),
                    "x": rx,
                    "y": ry,
                    "w": RES_W,
                    "h": RES_H,
                    "cy": ry + RES_H / 2,
                });
                res_positions.insert(instance_id.clone(), node.clone());
                res_nodes.push(node);
            }
        }
    }

    let instanced_rids: HashSet<String> =
        edge_specs.iter().map(|(_, rid, _)| rid.clone()).collect();
    let mut orphan_rids: Vec<String> = all_res
        .keys()
        .filter(|rid| !instanced_rids.contains(*rid))
        .cloned()
        .collect();
    orphan_rids.sort_by_key(|rid| (res_first_use_idx(rid), rid.clone()));

    for rid in orphan_rids {
        let res = &all_res[&rid];
        let col = res.col;
        let col_base = res_col_base(col);
        let mut y = 55;
        while !row_fits(&col_slots, col, col_base, y, RES_W, RES_H) {
            y += RES_H + 10;
        }
        claim_row(&mut col_slots, col, col_base, y, RES_W, RES_H);
        let node = json!({
            "id": rid,
            "rid": rid,
            "name": res.name,
            "type": res.rtype,
            "col": res.col,
            "line": res.line,
            "shape": classify_resource_shape(&res.rtype),
            "x": col_base,
            "y": y,
            "w": RES_W,
            "h": RES_H,
            "cy": y + RES_H / 2,
        });
        res_positions.insert(rid.clone(), node.clone());
        res_nodes.push(node);
    }
    layout["res_nodes"] = json!(res_nodes);

    let mut res_edges = Vec::new();
    let mut seen_res_edges: HashSet<(String, String)> = HashSet::new();
    for (pname, rid, etype) in &edge_specs {
        let instance_id = format!("{rid}@{pname}");
        let target = if res_positions.contains_key(&instance_id) {
            instance_id
        } else {
            rid.clone()
        };
        if !res_positions.contains_key(&target) {
            continue;
        }
        let key = (pname.clone(), target.clone());
        if !seen_res_edges.insert(key) {
            continue;
        }
        let Some(&from_cy) = para_cy.get(pname) else {
            continue;
        };
        let rp = &res_positions[&target];
        let from_node = layout["para_nodes"]
            .as_array()
            .and_then(|arr| arr.iter().find(|p| p["name"] == *pname));
        let x1 = from_node
            .map(|p| p["x"].as_i64().unwrap_or(0) + p["w"].as_i64().unwrap_or(PARA_W as i64))
            .unwrap_or((PARA_X + PARA_W) as i64);
        res_edges.push(json!({
            "from_para": pname,
            "rid": target,
            "x1": x1,
            "y1": from_cy,
            "x2": rp["x"],
            "y2": rp["cy"],
            "type": etype,
        }));
    }
    layout["res_edges"] = json!(res_edges);

    // PERFORM edges
    let thru_groups = hints.block_groups.clone();
    let mut perform_edges = Vec::new();
    for (para, perf) in collect_perform_targets(paragraphs, false) {
        let target = &perf.target;
        if !para_cy.contains_key(target) {
            continue;
        }
        let thru = perf.thru.as_deref();
        let mut condition = perf.condition.clone().unwrap_or_default();
        let lane = perform_lane(&hints.perform_lanes, &para.name, target, &condition);
        let route = if dispatcher == Some(para.name.as_str()) && thru.is_some() {
            "bus"
        } else {
            "down"
        };

        if condition.is_empty() {
            if let Some(bid) = hints.para_block.get(target)
                && let Some(grp) = thru_groups
                    .iter()
                    .find(|g| g.get("id").and_then(|v| v.as_str()) == Some(bid.as_str()))
                    && let Some(lbl) = grp
                        .get("label")
                        .and_then(|v| v.as_str())
                        .filter(|s| !s.is_empty())
                    {
                        condition = lbl.to_string();
                    }
            if condition.is_empty()
                && let Some(thru_name) = thru {
                    if !hidden.contains(thru_name) {
                        let parts: Vec<&str> = thru_name.split('-').collect();
                        let short =
                            if parts.len() >= 2 && parts[0].chars().all(|c| c.is_ascii_digit()) {
                                parts[1..].join("-")
                            } else {
                                thru_name.to_string()
                            };
                        if !short.is_empty() && short.to_uppercase() != "EXIT" {
                            condition =
                                format!("THRU {}", &short.chars().take(18).collect::<String>());
                        } else {
                            condition = "PERFORM".into();
                        }
                    } else if thru.is_some() {
                        condition = "PERFORM".into();
                    }
                }
        }

        perform_edges.push(json!({
            "from": para.name,
            "to": target,
            "thru": thru,
            "condition": condition,
            "route": route,
            "lane": lane,
        }));
    }
    layout["perform_edges"] = json!(perform_edges);

    // GO TO edges
    let para_idx = paragraph_index(program);
    let mut goto_edges = Vec::new();
    let mut seen_goto: HashSet<(String, String)> = HashSet::new();
    for (from_p, to_p, line) in collect_goto_edges(paragraphs) {
        if hidden.contains(&from_p) {
            continue;
        }
        let Some(vis_to) = resolve_visible_paragraph(&to_p, hidden, paragraphs, &para_idx) else {
            continue;
        };
        if vis_to == from_p && !to_p.to_uppercase().ends_with("-EXIT") {
            continue;
        }
        if !para_cy.contains_key(&from_p) || !para_cy.contains_key(&vis_to) {
            continue;
        }
        let key = (from_p.clone(), vis_to.clone());
        if !seen_goto.insert(key) {
            continue;
        }
        let label = if vis_to != to_p {
            format!("GO TO {to_p}")
        } else {
            format!("GO TO {to_p}")
        };
        goto_edges.push(json!({
            "from": from_p,
            "to": vis_to,
            "line": line,
            "label": label,
        }));
    }
    layout["goto_edges"] = json!(goto_edges);

    let entry_para = if dispatcher.is_some_and(|d| para_cy.contains_key(d)) {
        dispatcher
    } else {
        para_order
            .iter()
            .min_by_key(|(_, idx)| *idx)
            .map(|(n, _)| n.as_str())
    };
    layout_copy_edges(&mut layout, program, hidden, entry_para, &para_cy);

    layout["thru_groups"] = json!(thru_groups);
    assign_edge_corridors(&mut layout);
    expand_copy_route_gap(&mut layout);
    let gutter_w = layout["gutter_w"].as_i64().unwrap_or(gutter_w as i64) as i32;
    let para_x = layout["para_x"].as_i64().unwrap_or(PARA_X as i64) as i32;

    // Drop empty resource columns and tighten horizontal canvas
    let right_res: Vec<Value> = layout["res_nodes"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter(|r| r.get("col").and_then(|v| v.as_i64()).unwrap_or(0) >= 0)
                .cloned()
                .collect()
        })
        .unwrap_or_default();

    let used_col_idxs: Vec<usize> = {
        let mut cols: HashSet<usize> = HashSet::new();
        for r in &right_res {
            if let Some(c) = r.get("col").and_then(|v| v.as_u64()) {
                cols.insert(c as usize);
            }
        }
        let mut v: Vec<_> = cols.into_iter().collect();
        v.sort_unstable();
        v
    };

    if !used_col_idxs.is_empty() {
        let mut col_bases: HashMap<usize, i32> = HashMap::new();
        let mut x_cursor = para_x + PARA_W + gutter_w;
        let mut res_nodes_mut = layout["res_nodes"].as_array().cloned().unwrap_or_default();

        for &old_col in &used_col_idxs {
            let in_col: Vec<usize> = res_nodes_mut
                .iter()
                .enumerate()
                .filter(|(_, r)| r.get("col").and_then(|v| v.as_u64()) == Some(old_col as u64))
                .map(|(i, _)| i)
                .collect();
            if in_col.is_empty() {
                continue;
            }
            let min_x = in_col
                .iter()
                .map(|&i| res_nodes_mut[i]["x"].as_i64().unwrap_or(0))
                .min()
                .unwrap_or(0);
            let dx = x_cursor - min_x as i32;
            for &i in &in_col {
                let nx = res_nodes_mut[i]["x"].as_i64().unwrap_or(0) + dx as i64;
                res_nodes_mut[i]["x"] = json!(nx);
                let h = res_nodes_mut[i]["h"].as_i64().unwrap_or(RES_H as i64);
                let y = res_nodes_mut[i]["y"].as_i64().unwrap_or(0);
                res_nodes_mut[i]["cy"] = json!(y + h / 2);
            }
            col_bases.insert(old_col, x_cursor);
            let max_x = in_col
                .iter()
                .map(|&i| {
                    res_nodes_mut[i]["x"].as_i64().unwrap_or(0)
                        + res_nodes_mut[i]["w"].as_i64().unwrap_or(RES_W as i64)
                })
                .max()
                .unwrap_or(0);
            x_cursor = max_x as i32 + RES_COL_GAP;
        }

        let col_remap: HashMap<usize, usize> = used_col_idxs
            .iter()
            .enumerate()
            .map(|(new, &old)| (old, new))
            .collect();
        for r in &mut res_nodes_mut {
            if let Some(c) = r.get("col").and_then(|v| v.as_u64())
                && let Some(&new_c) = col_remap.get(&(c as usize)) {
                    r["col"] = json!(new_c);
                }
        }
        layout["res_nodes"] = json!(res_nodes_mut);

        let res_cols: Vec<Value> = used_col_idxs
            .iter()
            .enumerate()
            .map(|(i, &old)| {
                json!({
                    "name": RES_COL_NAMES.get(i).unwrap_or(&RES_COL_NAMES[0]),
                    "type": RES_COL_TYPES.get(i).unwrap_or(&RES_COL_TYPES[0]),
                    "x": col_bases.get(&old).copied().unwrap_or(x_cursor),
                    "w": RES_W,
                })
            })
            .collect();
        layout["res_cols"] = json!(res_cols);

        let max_res_x = right_res
            .iter()
            .map(|r| r["x"].as_i64().unwrap_or(0) + r["w"].as_i64().unwrap_or(RES_W as i64))
            .max()
            .unwrap_or(0);
        layout["canvas_w"] = json!((max_res_x + 40).max((para_x + PARA_W + 40) as i64));
    } else {
        layout["res_cols"] = json!([]);
        layout["canvas_w"] = json!((para_x + PARA_W + 40).max(COPY_MARGIN + 40));
    }

    let copy_panel = layout.get("copy_panel").cloned();
    let gap_after = copy_panel
        .as_ref()
        .and_then(|cp| cp.get("gapAfter"))
        .and_then(|v| v.as_i64())
        .unwrap_or(COPY_PARA_GAP as i64) as i32;
    let copy_right = copy_panel
        .as_ref()
        .map(|cp| {
            cp["x"].as_i64().unwrap_or(0) as i32 + cp["w"].as_i64().unwrap_or(0) as i32 + gap_after
        })
        .unwrap_or(0);
    let canvas_w = layout["canvas_w"].as_i64().unwrap_or(CANVAS_W as i64);
    layout["canvas_w"] = json!(canvas_w.max(copy_right as i64));

    let max_para_y = layout["para_nodes"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .map(|p| p["y"].as_i64().unwrap_or(0) + p["h"].as_i64().unwrap_or(PARA_H as i64))
                .max()
                .unwrap_or(300)
        })
        .unwrap_or(300);
    let max_res_y = layout["res_nodes"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .map(|r| r["y"].as_i64().unwrap_or(0) + r["h"].as_i64().unwrap_or(RES_H as i64))
                .max()
                .unwrap_or(0)
        })
        .unwrap_or(0);
    let copy_bottom = copy_panel
        .as_ref()
        .map(|cp| cp["y"].as_i64().unwrap_or(0) + cp["h"].as_i64().unwrap_or(0))
        .unwrap_or(0);
    layout["canvas_h"] = json!(
        [max_para_y, max_res_y, copy_bottom]
            .into_iter()
            .max()
            .unwrap_or(300)
            + 70
    );
    layout["layout_mode"] = json!("vertical");
    layout["section_labels"] = json!(build_section_labels(&layout, &para_to_section));

    layout
}
