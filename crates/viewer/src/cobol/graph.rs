//! COBOL graph payload for React Flow clients.

use serde_json::{Value, json};

fn cobol_ui_theme(theme: &str) -> Value {
    if theme == "light" {
        json!({
            "bg": "#f6f8fa",
            "nodeText": "#1f2328",
            "nodeSub": "#656d76",
            "flowColor": "#8c959f",
            "perfColor": "#0ea5e9",
            "gotoColor": "#bc4c00",
            "resColor": "rgba(80,120,180,0.45)",
            "selColor": "#0ea5e9",
            "colors": {
                "paragraph": ["#fff3e0", "#bf8700"],
                "entry": ["#e6f4ea", "#1a7f37"],
                "terminal": ["#f3e8ff", "#8250df"],
                "error": ["#ffeef0", "#cf222e"],
                "copy": ["#f3e8ff", "#8250df"],
                "file": ["#ddf4ff", "#0969da"],
                "db2": ["#e6f4ea", "#1a7f37"],
                "cics": ["#e0f7fa", "#0e7490"],
                "called": ["#ddf4ff", "#0969da"],
            },
            "resColors": {
                "file": "#0ea5e9",
                "db2": "#1a7f37",
                "cics": "#0e7490",
                "called": "#8250df",
            },
        })
    } else {
        json!({
            "bg": "#0d0c0c",
            "nodeText": "#fafafa",
            "nodeSub": "#a1a1aa",
            "flowColor": "#52525b",
            "perfColor": "#0ea5e9",
            "gotoColor": "#f97316",
            "resColor": "rgba(100,140,180,0.55)",
            "selColor": "#0ea5e9",
            "colors": {
                "paragraph": ["#2a1f0a", "#eab308"],
                "entry": ["#122b1e", "#22c55e"],
                "terminal": ["#1e1430", "#a78bfa"],
                "error": ["#2d1212", "#ef4444"],
                "copy": ["#1e1838", "#a78bfa"],
                "file": ["#0c1929", "#0ea5e9"],
                "db2": ["#122b1e", "#22c55e"],
                "cics": ["#0c2a2e", "#22d3ee"],
                "called": ["#1a2c46", "#38bdf8"],
            },
            "resColors": {
                "file": "#0ea5e9",
                "db2": "#22c55e",
                "cics": "#22d3ee",
                "called": "#a78bfa",
            },
        })
    }
}

fn build_swimlanes(layout: &Value) -> Vec<Value> {
    let mut lanes = Vec::new();
    let para_x = layout["para_x"].as_i64().unwrap_or(240);
    let para_w = layout["para_w"].as_i64().unwrap_or(190);
    if let Some(copy) = layout.get("copy_panel") {
        lanes.push(json!({
            "id": "copy",
            "label": copy.get("name").or(copy.get("label")).and_then(|v| v.as_str()).unwrap_or("COPY BOOKS").to_uppercase(),
            "x": copy["x"],
            "w": copy["w"],
        }));
    }
    lanes.push(json!({
        "id": "procedure",
        "label": "PROCEDURE",
        "x": para_x,
        "w": para_w,
    }));
    if let Some(cols) = layout.get("res_cols").and_then(|v| v.as_array()) {
        for col in cols {
            let col_type = col.get("type").and_then(|v| v.as_str()).unwrap_or("");
            let label: String = match col_type {
                "file" => "FILES".into(),
                "db2" => "DB2 TABLES".into(),
                "cics" => "CICS".into(),
                "called" => "CALLED".into(),
                _ => col
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or(col_type)
                    .to_uppercase(),
            };
            lanes.push(json!({
                "id": format!("res:{col_type}"),
                "label": label,
                "x": col["x"],
                "w": col.get("w").unwrap_or(&json!(110)),
            }));
        }
    }
    lanes
}

/// Canvas-ready COBOL flow graph as JSON for React clients.
pub fn build_cobol_graph_payload(layout: &Value, theme: &str) -> Value {
    let dark_ui = cobol_ui_theme("dark");
    let light_ui = cobol_ui_theme("light");
    let ui = if theme == "light" {
        &light_ui
    } else {
        &dark_ui
    };

    let sub_map_para = |shape: &str, ptype: &str| -> &'static str {
        match shape {
            "terminator" => "START/END",
            "process" => "PROCESS",
            "decision" => "DECISION",
            "io" => "I/O",
            "subprocess" => "SUBROUTINE",
            _ => match ptype {
                "entry" => "START",
                "terminal" => "END",
                "error" => "END",
                _ => "PROCESS",
            },
        }
    };

    let mut nodes = Vec::new();
    if let Some(paras) = layout.get("para_nodes").and_then(|v| v.as_array()) {
        for p in paras {
            let shape = p
                .get("shape")
                .and_then(|v| v.as_str())
                .or(p.get("type").and_then(|v| v.as_str()))
                .unwrap_or("process");
            let ptype = p
                .get("type")
                .and_then(|v| v.as_str())
                .unwrap_or("paragraph");
            let detail = p
                .get("tag")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .map(String::from)
                .or_else(|| {
                    p.get("section")
                        .and_then(|v| v.as_str())
                        .map(|s| format!("§ {s}"))
                })
                .or_else(|| p.get("line").map(|l| format!("line {l}")));
            nodes.push(json!({
                "id": format!("para:{}", p["name"].as_str().unwrap_or("")),
                "cat": "para",
                "type": ptype,
                "shape": shape,
                "sub": sub_map_para(shape, ptype),
                "label": p["name"],
                "detail": detail,
                "x": p["x"],
                "y": p["y"],
                "w": p["w"],
                "h": p["h"],
                "line": p.get("line"),
                "blockId": p.get("block_id"),
            }));
        }
    }

    if let Some(res_list) = layout.get("res_nodes").and_then(|v| v.as_array()) {
        for r in res_list {
            let rtype = r.get("type").and_then(|v| v.as_str()).unwrap_or("file");
            let shape = r
                .get("shape")
                .and_then(|v| v.as_str())
                .unwrap_or("cylinder");
            nodes.push(json!({
                "id": r["id"],
                "cat": "res",
                "type": rtype,
                "shape": shape,
                "sub": rtype.to_uppercase(),
                "label": r["name"],
                "detail": "",
                "x": r["x"],
                "y": r["y"],
                "w": r["w"],
                "h": r["h"],
                "line": r.get("line"),
            }));
        }
    }

    let mut edges = Vec::new();
    if let Some(flow) = layout.get("flow_edges").and_then(|v| v.as_array()) {
        for e in flow {
            edges.push(json!({
                "from": format!("para:{}", e["from"].as_str().unwrap_or("")),
                "to": format!("para:{}", e["to"].as_str().unwrap_or("")),
                "kind": "flow",
            }));
        }
    }
    if let Some(perfs) = layout.get("perform_edges").and_then(|v| v.as_array()) {
        for e in perfs {
            let mut edge = json!({
                "from": format!("para:{}", e["from"].as_str().unwrap_or("")),
                "to": format!("para:{}", e["to"].as_str().unwrap_or("")),
                "kind": "perform",
                "thru": e.get("thru").and_then(|v| v.as_bool()).unwrap_or(false),
            });
            if let Some(c) = e.get("condition") {
                edge["condition"] = c.clone();
            }
            edges.push(edge);
        }
    }
    if let Some(gotos) = layout.get("goto_edges").and_then(|v| v.as_array()) {
        for e in gotos {
            edges.push(json!({
                "from": format!("para:{}", e["from"].as_str().unwrap_or("")),
                "to": format!("para:{}", e["to"].as_str().unwrap_or("")),
                "kind": "goto",
                "label": e.get("label").unwrap_or(&json!("GO TO")),
            }));
        }
    }
    if let Some(res_e) = layout.get("res_edges").and_then(|v| v.as_array()) {
        for e in res_e {
            if let Some(rid) = e.get("rid") {
                edges.push(json!({
                    "from": format!("para:{}", e["from_para"].as_str().unwrap_or("")),
                    "to": rid,
                    "kind": "res",
                    "resType": e.get("type").unwrap_or(&json!("file")),
                }));
            }
        }
    }
    if let Some(copy_e) = layout.get("copy_edges").and_then(|v| v.as_array()) {
        for e in copy_e {
            edges.push(json!({
                "from": e.get("from").cloned().unwrap_or(json!("")),
                "to": e.get("to").cloned().unwrap_or(json!("")),
                "kind": "copy",
                "line": e.get("line"),
            }));
        }
    }

    let para_x = layout["para_x"].as_i64().unwrap_or(240);
    let para_w = layout["para_w"].as_i64().unwrap_or(190);
    let route_zone = json!({
        "leftGutterLeft": para_x - 80,
        "leftGutterRight": para_x - 6,
        "rightGutterLeft": para_x + para_w + 8,
        "labelLaneRight": para_x - 16,
    });

    json!({
        "nodes": nodes,
        "edges": edges,
        "sections": layout.get("section_labels").cloned().unwrap_or(json!([])),
        "resCols": layout.get("res_cols"),
        "copyPanel": layout.get("copy_panel"),
        "routeZone": route_zone,
        "thruGroups": layout.get("thru_groups").cloned().unwrap_or(json!([])),
        "layoutMode": layout.get("layout_mode").unwrap_or(&json!("linear")),
        "paraX": para_x,
        "paraW": para_w,
        "corridorGap": layout.get("corridor_gap").unwrap_or(&json!(10)),
        "corridorCols": layout.get("corridor_cols").unwrap_or(&json!(8)),
        "leftCorridorCols": layout.get("left_corridor_cols").unwrap_or(&json!(8)),
        "rightCorridorCols": layout.get("right_corridor_cols").unwrap_or(&json!(1)),
        "baseW": layout.get("canvas_w").unwrap_or(&json!(1200)),
        "baseH": layout.get("canvas_h").unwrap_or(&json!(400)),
        "divInfo": layout.get("division_info").cloned().unwrap_or(json!({})),
        "programMeta": layout.get("program_meta").cloned().unwrap_or(json!({})),
        "themes": { "dark": dark_ui.clone(), "light": light_ui.clone() },
        "ui": ui.clone(),
        "swimlanes": build_swimlanes(layout),
    })
}
