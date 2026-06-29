use std::collections::HashMap;
use std::path::PathBuf;

use reliq_ai::chat;
use reliq_cache_db::CacheDb;
use reliq_datasets::handle_datasets_route;
use reliq_estate_engine::{
    get_build_job, is_building, load_store_from_disk, recompute_stats, start_estate_build,
};
use reliq_graph::{analyze_impact, build_semantic_ir, discover_entry_points, search_business_logic};
use reliq_jobs::handle_jobs_route;
use reliq_runtime::create_runtime;
use reliq_terminal::handle_terminal_route;
use reliq_viewer::{build_viewer_html, get_outline_symbols};
use reliq_workspace::{
    apply_feedback, build_subgraph, create_service, export_estate_cypher_script, list_feedback,
    new_feedback, pick_entry_program, EstateQueryEngine,
};
use serde::Deserialize;
use serde_json::{json, Value};

fn wrap_ir(project_id: &str, intent: &str, payload: Value) -> Value {
    let mut obj = payload.as_object().cloned().unwrap_or_default();
    obj.insert("request_id".to_string(), json!(format!("req-{}", uuid_simple())));
    obj.insert("project_id".to_string(), json!(project_id));
    obj.insert("intent".to_string(), json!(intent));
    Value::Object(obj)
}

fn uuid_simple() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let t = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    format!("{:x}", t)
}

/// Dispatch an API request (same surface as the Python FastAPI server).
pub fn dispatch(
    method: String,
    path: String,
    query: Option<HashMap<String, String>>,
    body: Option<Value>,
) -> Result<Value, String> {
    let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
    let parts_with_root: Vec<&str> = std::iter::once("").chain(parts.iter().copied()).collect();

    if path == "/health" {
        return Ok(json!({ "status": "ok" }));
    }

    // /terminal/*
    if parts_with_root.len() >= 3 && parts_with_root[1] == "terminal" {
        return handle_terminal_route(parts_with_root[2], body);
    }

    // /datasets/*
    if parts_with_root.len() >= 2 && parts_with_root[1] == "datasets" {
        return handle_datasets_route(&parts_with_root, &method, body);
    }

    // /jobs/*
    if parts_with_root.len() >= 2 && parts_with_root[1] == "jobs" {
        return handle_jobs_route(&parts_with_root, &method, body);
    }

    // POST /v1/projects/register
    if path == "/v1/projects/register" {
        return handle_register(body);
    }

    // /v1/projects/connections
    if parts_with_root.len() == 4 && parts_with_root[1] == "v1" && parts_with_root[2] == "projects" && parts_with_root[3] == "connections" {
        let rt = create_runtime();
        return Ok(json!({ "connections": rt.list_connections() }));
    }

    // /v1/projects/connections/{id}/connect
    if parts_with_root.len() == 5
        && parts_with_root[1] == "v1"
        && parts_with_root[2] == "projects"
        && parts_with_root[3] == "connections"
    {
        let rt = create_runtime();
        return Ok(rt.connect(parts_with_root[4]));
    }

    if parts_with_root.len() < 4 || parts_with_root[1] != "v1" || parts_with_root[2] != "projects" {
        return Err(format!("Endpoint not implemented: {path}"));
    }

    let project_id = parts_with_root[3];
    let service = create_service();

    // Route by suffix
    match parts_with_root[4..] {
        ["workspace"] => {
            let mut resp = service.get_workspace(project_id).map_err(|e| e.to_string())?;
            if let Ok(root) = service.resolve_project(project_id) {
                let db_stats = CacheDb::new(&root).cache_stats();
                for (k, v) in db_stats {
                    resp.cache.insert(k, v);
                }
            }
            serde_json::to_value(resp).map_err(|e| e.to_string())
        }
        ["tree"] => {
            let ext = query.as_ref().and_then(|q| q.get("ext").cloned());
            let resp = service.get_tree(project_id, ext).map_err(|e| e.to_string())?;
            serde_json::to_value(resp).map_err(|e| e.to_string())
        }
        ["file", "outline"] => {
            let file_path = q_param(&query, "path")?;
            let file_resp = service.get_file(project_id, &file_path).map_err(|e| e.to_string())?;
            let symbols = get_outline_symbols(&file_resp.content, &file_resp.extension);
            Ok(json!({
                "path": file_path,
                "extension": file_resp.extension,
                "symbols": symbols
            }))
        }
        ["file", "references"] => {
            let file_path = query.as_ref().and_then(|q| q.get("path").cloned()).unwrap_or_default();
            service.file_references(project_id, &file_path).map_err(|e| e.to_string())
        }
        ["file"] => handle_file(&service, project_id, &method, &query, body),
        ["viewer"] => {
            let file_path = q_param(&query, "path")?;
            let file_resp = service.get_file(project_id, &file_path).map_err(|e| e.to_string())?;
            let ext = file_resp.extension.to_lowercase();
            let kind = viewer_kind(&ext);
            let html = build_viewer_html(&file_resp.content, &file_resp.name, &ext);
            Ok(json!({ "path": file_path, "kind": kind, "html": html }))
        }
        ["reindex"] => service.reindex(project_id).map_err(|e| e.to_string()),
        ["estate", "status"] => handle_estate_status(project_id, &service),
        ["estate", "build"] => handle_estate_build(project_id, &service, &query),
        ["estate", "entry-program"] => {
            let snap = service.get_estate(project_id).ok();
            if let Some(ref s) = snap {
                if let Some(prog) = pick_entry_program(s) {
                    return Ok(json!({ "found": true, "program": prog }));
                }
            }
            Ok(json!({ "found": false, "program": null }))
        }
        ["estate", "graph"] => {
            let limit = query
                .as_ref()
                .and_then(|q| q.get("limit"))
                .and_then(|v| v.parse().ok())
                .unwrap_or(500usize);
            if let Ok(snap) = service.get_estate(project_id) {
                let entities: Vec<Value> = snap.entities.values().take(limit).map(|e| json!(e)).collect();
                let edges: Vec<Value> = snap.edges.iter().take(limit * 2).map(|e| json!(e)).collect();
                Ok(json!({
                    "entities": entities,
                    "edges": edges,
                    "total_entities": snap.entities.len()
                }))
            } else {
                Ok(json!({ "entities": [], "edges": [], "total_entities": 0 }))
            }
        }
        ["chat"] => handle_chat(project_id, &service, body),
        ["knowledge", "inventory"] => handle_knowledge_inventory(project_id, &service),
        ["knowledge", "feedback"] if method == "GET" => {
            let snap = service.get_estate(project_id).map_err(|e| e.to_string())?;
            let items: Vec<Value> = list_feedback(&snap)
                .iter()
                .map(|f| {
                    json!({
                        "id": f.id, "action": f.action, "payload": f.payload,
                        "created_at": f.created_at, "note": f.note
                    })
                })
                .collect();
            Ok(json!({ "feedback": items }))
        }
        ["knowledge", "feedback"] if method == "POST" => handle_knowledge_feedback_apply(project_id, &service, body),
        ["knowledge", "neo4j-export"] => {
            let snap = service.get_estate(project_id).map_err(|e| e.to_string())?;
            let script = export_estate_cypher_script(&snap);
            Ok(json!({
                "cypher": script,
                "entity_count": snap.entities.len(),
                "edge_count": snap.edges.len()
            }))
        }
        ["search_business_logic"] => handle_search(project_id, &service, body),
        ["find_entry_points"] => handle_entry_points(project_id, &service, body),
        ["impact_analysis"] => handle_impact(project_id, &service, body),
        ["dashboard"] => handle_dashboard(project_id, &service),
        ["dependency", "subgraph"] => handle_subgraph(project_id, &service, &query),
        ["program", "intelligence"] => handle_program_intelligence(project_id, &service, &query),
        ["jobs", "explorer"] => handle_jobs_explorer(project_id, &service),
        ["jobs", job_id, "spool"] => {
            let rt = create_runtime();
            let root = service.resolve_project(project_id).map_err(|e| e.to_string())?;
            let snap = service.get_estate(project_id).ok();
            let eid = format!("jcl_job:{}", job_id.to_uppercase());
            let source = snap
                .as_ref()
                .and_then(|s| s.entities.get(&eid))
                .and_then(|e| e.source_files.first())
                .map(|s| s.as_str());
            Ok(rt.generate_spool(job_id, source, Some(root.as_path())))
        }
        ["jobs", job_id, "rerun"] => Ok(create_runtime().rerun_job(job_id)),
        ["datasets", "explorer"] => handle_datasets_explorer(project_id, &service),
        ["build_semantic_ir"] => {
            let snap = service.get_estate(project_id).map_err(|e| e.to_string())?;
            Ok(build_semantic_ir(&snap, project_id))
        }
        _ => Err(format!("Endpoint not implemented: {path}")),
    }
}

fn q_param(query: &Option<HashMap<String, String>>, key: &str) -> Result<String, String> {
    query
        .as_ref()
        .and_then(|q| q.get(key).cloned())
        .ok_or_else(|| format!("Missing '{key}' query parameter"))
}

fn viewer_kind(ext: &str) -> &'static str {
    if matches!(ext, "jcl" | "prc" | "proc") {
        "jcl"
    } else if matches!(ext, "cbl" | "cob" | "cobol" | "cpy" | "sqb") {
        "cobol"
    } else {
        "generic"
    }
}

fn handle_register(body: Option<Value>) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct RegisterRequest {
        root_path: String,
        name: Option<String>,
    }
    let req: RegisterRequest =
        serde_json::from_value(body.ok_or("Invalid registration payload")?).map_err(|_| "Invalid registration payload".to_string())?;
    let service = create_service();
    let resp = service
        .register_project(PathBuf::from(req.root_path), req.name.unwrap_or_default())
        .map_err(|e| e.to_string())?;
    serde_json::to_value(resp).map_err(|e| e.to_string())
}

fn handle_file(
    service: &reliq_workspace::WorkspaceService,
    project_id: &str,
    method: &str,
    query: &Option<HashMap<String, String>>,
    body: Option<Value>,
) -> Result<Value, String> {
    if method == "GET" {
        let file_path = q_param(query, "path")?;
        let resp = service.get_file(project_id, &file_path).map_err(|e| e.to_string())?;
        return serde_json::to_value(resp).map_err(|e| e.to_string());
    }
    if method == "PUT" {
        #[derive(Deserialize)]
        struct SaveFileRequest { path: String, content: String }
        let req: SaveFileRequest = serde_json::from_value(body.ok_or("Invalid save file payload")?)
            .map_err(|_| "Invalid save file payload".to_string())?;
        let resp = service.save_file(project_id, &req.path, &req.content).map_err(|e| e.to_string())?;
        return serde_json::to_value(resp).map_err(|e| e.to_string());
    }
    Err("Method not allowed".to_string())
}

fn handle_estate_status(project_id: &str, service: &reliq_workspace::WorkspaceService) -> Result<Value, String> {
    let job = get_build_job(project_id);
    let root = service.resolve_project(project_id).map_err(|e| e.to_string())?;
    let index = service.ensure_index(project_id).map_err(|e| e.to_string())?;
    let store = service
        .get_estate(project_id)
        .ok()
        .or_else(|| load_store_from_disk(&root, &index));
    let entity_count = store.as_ref().map(|s| s.entities.len()).unwrap_or(0);
    let stats = CacheDb::new(&root).cache_stats();
    Ok(json!({
        "project_id": project_id,
        "entity_count": entity_count,
        "cache": stats,
        "built": entity_count > 0,
        "building": job.as_ref().map(|j| j.building).unwrap_or(false),
        "progress_pct": job.as_ref().map(|j| j.progress_pct).unwrap_or(if entity_count > 0 { 100 } else { 0 }),
        "current_file": job.as_ref().map(|j| j.current_file.as_str()).unwrap_or(""),
        "build_error": job.as_ref().map(|j| j.error.as_str()).unwrap_or(""),
    }))
}

fn handle_estate_build(
    project_id: &str,
    service: &reliq_workspace::WorkspaceService,
    query: &Option<HashMap<String, String>>,
) -> Result<Value, String> {
    let force = query
        .as_ref()
        .and_then(|q| q.get("force"))
        .map(|v| v == "true" || v == "1")
        .unwrap_or(false);

    if is_building(project_id) {
        let job = get_build_job(project_id);
        return Ok(json!({
            "project_id": project_id,
            "status": "already_running",
            "building": true,
            "progress_pct": job.as_ref().map(|j| j.progress_pct).unwrap_or(0),
            "current_file": job.as_ref().map(|j| j.current_file.as_str()).unwrap_or(""),
        }));
    }

    let root = service.resolve_project(project_id).map_err(|e| e.to_string())?;
    let index = service.ensure_index(project_id).map_err(|e| e.to_string())?;

    if !force {
        if let Some(snap) = load_store_from_disk(&root, &index) {
            let _ = service.cache_estate(project_id, snap.clone());
            let mut stats_snap = snap.clone();
            recompute_stats(&mut stats_snap);
            return Ok(json!({
                "project_id": project_id,
                "status": "ready",
                "building": false,
                "entity_count": stats_snap.entities.len(),
                "edge_count": stats_snap.edges.len(),
                "file_count": stats_snap.files.len(),
                "total_lines": stats_snap.stats.get("total_lines").cloned().unwrap_or(json!(0)),
            }));
        }
    }

    let pid = project_id.to_string();
    let result = start_estate_build(project_id, &root, index, force, move |snap| {
        let svc = create_service();
        let _ = svc.cache_estate(&pid, snap);
    });
    let mut out = result.as_object().cloned().unwrap_or_default();
    out.insert("project_id".to_string(), json!(project_id));
    Ok(Value::Object(out))
}

fn handle_chat(project_id: &str, service: &reliq_workspace::WorkspaceService, body: Option<Value>) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct ChatMessage { role: String, content: String }
    #[derive(Deserialize)]
    struct ChatRequest {
        message: String,
        #[serde(default)]
        history: Vec<ChatMessage>,
        focus: Option<HashMap<String, String>>,
    }
    let req: ChatRequest = serde_json::from_value(body.unwrap_or(json!({}))).unwrap_or(ChatRequest {
        message: String::new(),
        history: vec![],
        focus: None,
    });
    let ws = service.get_workspace(project_id).ok();
    let root = service.resolve_project(project_id).ok();
    let index = service.ensure_index(project_id).ok();
    let store = service
        .get_estate(project_id)
        .ok()
        .or_else(|| {
            root.as_ref()
                .and_then(|r| index.as_ref().and_then(|i| load_store_from_disk(r, i)))
        });
    let hist: Vec<(String, String)> = req
        .history
        .iter()
        .map(|m| (m.role.clone(), m.content.clone()))
        .collect();
    let resp = chat(
        &req.message,
        &hist,
        req.focus.as_ref(),
        ws.as_ref(),
        store.as_ref(),
        root.as_deref(),
        index.as_ref(),
    );
    Ok(json!({
        "answer": resp.answer,
        "sources": resp.sources,
        "context_preview": resp.context_preview
    }))
}

fn handle_knowledge_inventory(project_id: &str, service: &reliq_workspace::WorkspaceService) -> Result<Value, String> {
    let ws = service.get_workspace(project_id).map_err(|e| e.to_string())?;
    let snap = service.get_estate(project_id).map_err(|e| e.to_string())?;
    let qe = EstateQueryEngine::new(&snap);
    let mut by_kind = serde_json::Map::new();
    for ent in snap.entities.values() {
        let entry = by_kind.entry(ent.kind.clone()).or_insert(json!(0));
        if let Some(n) = entry.as_i64() {
            *entry = json!(n + 1);
        }
    }
    Ok(json!({
        "inventory": qe.inventory_summary(),
        "stats": snap.stats,
        "by_kind": by_kind,
        "file_count": ws.file_count,
        "edge_count": snap.edges.len()
    }))
}

fn handle_knowledge_feedback_apply(
    project_id: &str,
    service: &reliq_workspace::WorkspaceService,
    body: Option<Value>,
) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct FeedbackRequest {
        action: String,
        #[serde(default)]
        payload: HashMap<String, Value>,
        #[serde(default)]
        note: String,
    }
    let req: FeedbackRequest = serde_json::from_value(body.ok_or("Invalid feedback payload")?)
        .map_err(|_| "Invalid feedback payload".to_string())?;
    let mut snap = service.get_estate(project_id).map_err(|e| e.to_string())?;
    let fb = new_feedback(&req.action, req.payload, &req.note);
    let result = apply_feedback(&mut snap, &fb);
    service.persist_estate(project_id, &snap).map_err(|e| e.to_string())?;
    Ok(json!({
        "result": result,
        "feedback": {
            "id": fb.id, "action": fb.action, "payload": fb.payload,
            "created_at": fb.created_at, "note": fb.note
        }
    }))
}

fn handle_search(project_id: &str, service: &reliq_workspace::WorkspaceService, body: Option<Value>) -> Result<Value, String> {
    let query = body.as_ref().and_then(|b| b.get("query")).and_then(|v| v.as_str()).unwrap_or("");
    let max_results = body.as_ref().and_then(|b| b.get("max_results")).and_then(|v| v.as_u64()).unwrap_or(10) as usize;
    let snap = service.get_estate(project_id).map_err(|e| e.to_string())?;
    Ok(wrap_ir(project_id, "search_business_logic", search_business_logic(&snap, query, max_results)))
}

fn handle_entry_points(project_id: &str, service: &reliq_workspace::WorkspaceService, body: Option<Value>) -> Result<Value, String> {
    let max_results = body.as_ref().and_then(|b| b.get("max_results")).and_then(|v| v.as_u64()).unwrap_or(20) as usize;
    let snap = service.get_estate(project_id).map_err(|e| e.to_string())?;
    Ok(wrap_ir(project_id, "find_entry_points", discover_entry_points(&snap, max_results)))
}

fn handle_impact(project_id: &str, service: &reliq_workspace::WorkspaceService, body: Option<Value>) -> Result<Value, String> {
    let artifact_type = body.as_ref().and_then(|b| b.get("artifact_type")).and_then(|v| v.as_str()).unwrap_or("program");
    let artifact_name = body.as_ref().and_then(|b| b.get("artifact_name")).and_then(|v| v.as_str()).unwrap_or("");
    let radius = body.as_ref().and_then(|b| b.get("radius")).and_then(|v| v.as_u64()).unwrap_or(3) as usize;
    let snap = service.get_estate(project_id).map_err(|e| e.to_string())?;
    Ok(wrap_ir(
        project_id,
        "impact_analysis",
        analyze_impact(&snap, artifact_type, artifact_name, radius),
    ))
}

fn handle_dashboard(project_id: &str, service: &reliq_workspace::WorkspaceService) -> Result<Value, String> {
    let ws = service.get_workspace(project_id).map_err(|e| e.to_string())?;
    let snap = service.get_estate(project_id).unwrap_or_else(|_| empty_snapshot(&ws.root_path));
    let qe = EstateQueryEngine::new(&snap);
    let mut by_ext = serde_json::Map::new();
    for ext_stat in &ws.extensions {
        by_ext.insert(ext_stat.ext.clone(), json!(ext_stat.count));
    }
    Ok(json!({
        "file_count": ws.file_count,
        "extensions": by_ext,
        "estate": snap.stats,
        "inventory": qe.inventory_summary(),
        "cache": ws.cache
    }))
}

fn handle_subgraph(
    project_id: &str,
    service: &reliq_workspace::WorkspaceService,
    query: &Option<HashMap<String, String>>,
) -> Result<Value, String> {
    let root = service.resolve_project(project_id).map_err(|e| e.to_string())?;
    let snap = service.get_estate(project_id).map_err(|e| e.to_string())?;
    let center_name = query.as_ref().and_then(|q| q.get("center_name").cloned()).unwrap_or_default();
    let center_kind = query.as_ref().and_then(|q| q.get("center_kind").cloned()).unwrap_or_else(|| "program".to_string());
    let depth = query.as_ref().and_then(|q| q.get("depth")).and_then(|v| v.parse().ok()).unwrap_or(2usize);
    let max_nodes = query.as_ref().and_then(|q| q.get("max_nodes")).and_then(|v| v.parse().ok()).unwrap_or(500usize);
    let kind_filter = query.as_ref().and_then(|q| q.get("kind_filter")).map(|kf| {
        kf.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()
    });
    Ok(build_subgraph(
        &snap,
        root.as_path(),
        &center_kind,
        &center_name,
        depth,
        kind_filter,
        max_nodes,
    ))
}

fn handle_program_intelligence(
    project_id: &str,
    service: &reliq_workspace::WorkspaceService,
    query: &Option<HashMap<String, String>>,
) -> Result<Value, String> {
    let name = query.as_ref().and_then(|q| q.get("name").cloned()).unwrap_or_default();
    let kind = query.as_ref().and_then(|q| q.get("kind").cloned()).unwrap_or_else(|| "program".to_string());
    let snap = service.get_estate(project_id).map_err(|e| e.to_string())?;
    let entity_id = reliq_workspace::entity_id(&kind, &name);
    let Some(ent) = snap.entities.get(&entity_id) else {
        return Ok(json!({
            "entity": null, "impact": {}, "risk": "low",
            "fan_in": 0, "fan_out": 0, "dependency_count": 0, "navigator": {}
        }));
    };
    let qe = EstateQueryEngine::new(&snap);
    let fan_in = reliq_workspace::dependents_of(&snap, &entity_id).len();
    let fan_out = reliq_workspace::dependencies_of(&snap, &entity_id).len();
    let risk = if fan_in > 8 || fan_out > 12 { "high" } else if fan_in > 4 || fan_out > 6 { "medium" } else { "low" };
    let impact = qe.impact_of_entity(&kind, &name);
    let navigator = build_navigator(&snap);
    Ok(json!({
        "entity": ent,
        "impact": impact,
        "risk": risk,
        "fan_in": fan_in,
        "fan_out": fan_out,
        "dependency_count": fan_in + fan_out,
        "modified": snap.built_at,
        "criticality": ent.properties.get("criticality").cloned().unwrap_or(json!("standard")),
        "business_purpose": ent.properties.get("business_purpose").cloned().unwrap_or(json!(format!("Enterprise {kind} {name}"))),
        "owner": ent.properties.get("owner").cloned().unwrap_or(json!("Application Team")),
        "navigator": navigator,
        "ai_summary": format!("{name} is a {kind} with {fan_out} outbound and {fan_in} inbound dependencies. Risk: {risk}.")
    }))
}

fn build_navigator(snap: &reliq_workspace::EstateSnapshot) -> Value {
    let mut sections: HashMap<&str, Vec<Value>> = HashMap::from([
        ("programs", vec![]),
        ("copybooks", vec![]),
        ("jcl", vec![]),
        ("vsam", vec![]),
        ("db2", vec![]),
    ]);
    for ent in snap.entities.values() {
        let dep_count = reliq_workspace::dependencies_of(snap, &ent.id).len()
            + reliq_workspace::dependents_of(snap, &ent.id).len();
        let item = json!({
            "id": ent.id, "name": ent.name, "kind": ent.kind,
            "dependency_count": dep_count, "health": "healthy",
            "owner": ent.properties.get("owner").cloned().unwrap_or(json!("Application Team")),
            "ai_confidence": 0.92
        });
        match ent.kind.as_str() {
            "program" => sections.get_mut("programs").unwrap().push(item),
            "copybook" => sections.get_mut("copybooks").unwrap().push(item),
            "jcl_job" | "jcl_proc" => sections.get_mut("jcl").unwrap().push(item),
            "file" | "dataset" => sections.get_mut("vsam").unwrap().push(item),
            "table" => sections.get_mut("db2").unwrap().push(item),
            _ => {}
        }
    }
    json!(sections)
}

fn handle_jobs_explorer(project_id: &str, service: &reliq_workspace::WorkspaceService) -> Result<Value, String> {
    let rt = create_runtime();
    let snap = service.get_estate(project_id).ok();
    let mut jobs_raw: Vec<Value> = Vec::new();
    if let Some(ref s) = snap {
        for ent in s.entities.values() {
            if ent.kind == "jcl_job" {
                jobs_raw.push(json!({ "id": ent.id, "kind": ent.kind, "name": ent.name, "source_files": ent.source_files }));
            }
        }
    }
    if jobs_raw.is_empty() {
        jobs_raw.push(json!({ "id": "jcl_job:PAYRUN042", "kind": "jcl_job", "name": "PAYRUN042", "source_files": [] }));
    }
    let jobs: Vec<Value> = jobs_raw.iter().enumerate().map(|(i, j)| rt.enrich_job(j, i)).collect();
    Ok(json!({
        "jobs": jobs,
        "pipeline": rt.pipeline_counts(&jobs),
        "total": jobs.len()
    }))
}

fn handle_datasets_explorer(project_id: &str, service: &reliq_workspace::WorkspaceService) -> Result<Value, String> {
    let ws = service.get_workspace(project_id).map_err(|e| e.to_string())?;
    let snap = service.get_estate(project_id).ok();
    let mut tree: HashMap<String, Vec<Value>> = HashMap::new();

    if let Some(ref s) = snap {
        for ent in s.entities.values() {
            if matches!(ent.kind.as_str(), "dataset" | "file" | "data_file") {
                let lib = ent.properties.get("library").or(ent.properties.get("ddname"))
                    .and_then(|v| v.as_str()).unwrap_or("DATASETS").to_string();
                tree.entry(lib).or_default().push(json!({
                    "id": ent.id, "name": ent.name, "kind": ent.kind, "source_files": ent.source_files
                }));
            }
        }
    }

    if let Ok(index) = service.get_tree(project_id, None) {
        for group in index.groups {
            for file in group.files {
                let parts: Vec<&str> = file.path.split('/').collect();
                let lib = parts.first().unwrap_or(&"ROOT").to_string();
                tree.entry(lib).or_default().push(json!({
                    "id": file.path, "name": file.name, "kind": "file", "path": file.path
                }));
            }
        }
    }
    let _ = ws;

    let groups: Vec<Value> = tree
        .into_iter()
        .map(|(lib, mut items)| {
            items.sort_by(|a, b| {
                a.get("name").and_then(|v| v.as_str()).unwrap_or("")
                    .cmp(b.get("name").and_then(|v| v.as_str()).unwrap_or(""))
            });
            items.truncate(200);
            json!({ "library": lib, "items": items })
        })
        .collect();
    let total: usize = groups.iter().filter_map(|g| g.get("items").and_then(|v| v.as_array()).map(|a| a.len())).sum();
    Ok(json!({ "groups": groups, "total": total }))
}

fn empty_snapshot(root: &str) -> reliq_workspace::EstateSnapshot {
    reliq_workspace::EstateSnapshot {
        root: root.to_string(),
        entities: HashMap::new(),
        edges: vec![],
        files: HashMap::new(),
        feedback: vec![],
        stats: HashMap::new(),
        built_at: String::new(),
    }
}
