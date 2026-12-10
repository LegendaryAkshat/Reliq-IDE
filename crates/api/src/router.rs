use std::collections::HashMap;
use std::path::PathBuf;

use reliq_ai::{
    AiSettingsUpdate, build_lexical_index, chat, chat_stream, domain_search, embed_index,
    ensure_rag_index, is_embeddings_configured, masked_settings, merge_settings_update,
    rag_modes_available, rag_status_for_project, save_ai_settings, test_ai_connection,
};
use reliq_cache_db::CacheDb;
use reliq_estate_engine::{
    get_build_job, is_building, load_store_from_disk, recompute_stats, start_estate_build,
};
use reliq_graph::{
    analyze_clones, analyze_dead_code, analyze_field_impact, analyze_impact, build_semantic_ir,
    discover_entry_points, entity_ai_confidence, program_data_flow, search_business_logic,
    technical_summary,
};
use reliq_runtime::{MainframeConfig, create_runtime};
use reliq_terminal::handle_terminal_route;
use reliq_viewer::{build_viewer_response, get_outline_symbols};
use reliq_workspace::{
    EstateQueryEngine, apply_feedback, build_ranked_neighbors, build_subgraph, create_service,
    dataset_lineage, export_estate_cypher_script, jobs_for_program, list_feedback, new_feedback,
    pick_entry_program,
};

use crate::index_cache::{ensure_index_cached, handle_reindex};
use crate::investigations::{
    handle_delete_investigation, handle_export_investigation, handle_get_investigation,
    handle_list_investigations, handle_upsert_investigation,
};
use crate::memory::{
    handle_agents_execute, handle_memory_artifacts, handle_memory_clear_reuse,
    handle_memory_metrics, handle_memory_runs, handle_memory_settings, handle_memory_status,
    memory_migration_version,
};
use serde::Deserialize;
use serde_json::{Value, json};

fn wrap_ir(project_id: &str, intent: &str, payload: Value) -> Value {
    let mut obj = payload.as_object().cloned().unwrap_or_default();
    obj.insert(
        "request_id".to_string(),
        json!(format!("req-{}", uuid_simple())),
    );
    obj.insert("project_id".to_string(), json!(project_id));
    obj.insert("intent".to_string(), json!(intent));
    Value::Object(obj)
}

fn uuid_simple() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let t = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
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
        let ai = masked_settings();
        let rag_modes = rag_modes_available();
        let oidc = reliq_auth::oidc_status();
        let jes_live = MainframeConfig::from_env().is_some();
        return Ok(json!({
            "status": "ok",
            "ai_configured": ai.configured,
            "ai_provider": ai.provider.as_str(),
            "embeddings_available": ai.embeddings_available,
            "openai_key_set": ai.configured,
            "rag_modes": rag_modes,
            "memory_ready": true,
            "memory_migration_version": memory_migration_version(),
            "oidc_configured": oidc.oidc_configured,
            "oidc_issuer": oidc.issuer,
            "jes_runtime": if jes_live { "live" } else { "mock" },
        }));
    }

    if path == "/v1/settings/auth" && method == "GET" {
        let oidc = reliq_auth::oidc_status();
        return Ok(json!({
            "oidc_configured": oidc.oidc_configured,
            "oidc_issuer": oidc.issuer,
            "client_id_set": oidc.client_id_set,
        }));
    }

    if path == "/v1/audit" && method == "GET" {
        let limit = query
            .as_ref()
            .and_then(|q| q.get("limit"))
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(100)
            .min(1000);
        let events = reliq_auth::list_events(limit);
        return Ok(json!({ "events": events, "limit": limit }));
    }

    // GET /v1/knowledge/external-docs?q= — Jira + Confluence search
    if path == "/v1/knowledge/external-docs" && method == "GET" {
        return handle_external_docs(query);
    }

    if path == "/v1/settings/ai" {
        return match method.as_str() {
            "GET" => handle_get_ai_settings(),
            "PUT" => handle_put_ai_settings(body),
            _ => Err(format!("Method not allowed: {method}")),
        };
    }

    if path == "/v1/settings/ai/test" && method == "POST" {
        return handle_test_ai_settings(body);
    }

    // GET /v1/search/federated?q= — multi-repo stub (searches current project only)
    if path == "/v1/search/federated" && method == "GET" {
        return handle_federated_search(query, body);
    }

    // /terminal/*
    if parts_with_root.len() >= 3 && parts_with_root[1] == "terminal" {
        let action = parts_with_root[2..].join("/");
        return handle_terminal_route(&action, body);
    }

    // POST /v1/projects/register
    if path == "/v1/projects/register" {
        return handle_register(body);
    }

    // /v1/projects/connections
    if parts_with_root.len() == 4
        && parts_with_root[1] == "v1"
        && parts_with_root[2] == "projects"
        && parts_with_root[3] == "connections"
    {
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
            ensure_index_cached(&service, project_id).map_err(|e| e.to_string())?;
            let mut resp = service
                .get_workspace(project_id)
                .map_err(|e| e.to_string())?;
            if let Ok(root) = service.resolve_project(project_id) {
                let db_stats = CacheDb::new(&root).cache_stats();
                for (k, v) in db_stats {
                    resp.cache.insert(k, v);
                }
            }
            serde_json::to_value(resp).map_err(|e| e.to_string())
        }
        ["tree"] => {
            ensure_index_cached(&service, project_id).map_err(|e| e.to_string())?;
            let ext = query.as_ref().and_then(|q| q.get("ext").cloned());
            let resp = service
                .get_tree(project_id, ext)
                .map_err(|e| e.to_string())?;
            serde_json::to_value(resp).map_err(|e| e.to_string())
        }
        ["file", "outline"] => {
            let file_path = q_param(&query, "path")?;
            let file_resp = service
                .get_file(project_id, &file_path)
                .map_err(|e| e.to_string())?;
            let symbols = get_outline_symbols(&file_resp.content, &file_resp.extension);
            Ok(json!({
                "path": file_path,
                "extension": file_resp.extension,
                "symbols": symbols
            }))
        }
        ["file", "references"] => {
            let file_path = query
                .as_ref()
                .and_then(|q| q.get("path").cloned())
                .unwrap_or_default();
            service
                .file_references(project_id, &file_path)
                .map_err(|e| e.to_string())
        }
        ["file"] => handle_file(&service, project_id, &method, &query, body),
        ["viewer"] => {
            let file_path = q_param(&query, "path")?;
            let theme = query
                .as_ref()
                .and_then(|q| q.get("theme").cloned())
                .unwrap_or_else(|| "dark".to_string());
            let force_refresh = query
                .as_ref()
                .and_then(|q| q.get("refresh").cloned())
                .is_some_and(|v| matches!(v.as_str(), "1" | "true" | "yes"));
            let file_resp = service
                .get_file(project_id, &file_path)
                .map_err(|e| e.to_string())?;
            let root = service
                .resolve_project(project_id)
                .map_err(|e| e.to_string())?;
            let index = ensure_index_cached(&service, project_id).ok();
            let mut resp = build_viewer_response(
                &root,
                &file_path,
                &file_resp.content,
                &file_resp.name,
                &file_resp.extension,
                &theme,
                index.as_ref(),
                force_refresh,
            );
            if matches!(
                file_resp.extension.to_lowercase().as_str(),
                "cpy" | "copy" | "prc" | "proc"
            ) {
                let store = service.get_estate(project_id).ok();
                let used_by =
                    reliq_workspace::used_by_to_json(&reliq_workspace::collect_file_used_by(
                        store.as_deref(),
                        index.as_ref(),
                        &root,
                        &file_path,
                        &file_resp.extension,
                    ));
                if let Some(obj) = resp.as_object_mut() {
                    obj.insert("used_by".to_string(), json!(used_by));
                }
            }
            Ok(resp)
        }
        ["reindex"] => {
            #[derive(Deserialize)]
            struct ReindexRequest {
                extra_ignore: Option<Vec<String>>,
            }
            let extra = body
                .and_then(|b| serde_json::from_value::<ReindexRequest>(b).ok())
                .and_then(|r| r.extra_ignore);
            handle_reindex(&service, project_id, extra)
        }
        ["estate", "status"] => handle_estate_status(project_id, &service),
        ["estate", "build"] => handle_estate_build(project_id, &service, &query),
        ["estate", "entities"] => handle_estate_entities(project_id, &service, &query),
        ["estate", "edges"] => handle_estate_edges(project_id, &service, &query),
        ["estate", "entry-program"] => {
            let snap = service.get_estate(project_id).ok();
            if let Some(ref s) = snap
                && let Some(prog) = pick_entry_program(s)
            {
                return Ok(json!({ "found": true, "program": prog }));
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
                let entities: Vec<Value> = snap
                    .entities
                    .values()
                    .take(limit)
                    .map(|e| json!(e))
                    .collect();
                let edges: Vec<Value> = snap
                    .edges
                    .iter()
                    .take(limit * 2)
                    .map(|e| json!(e))
                    .collect();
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
        ["chat", "stream"] => handle_chat_stream(project_id, &service, body),
        ["rag", "status"] => handle_rag_status(project_id, &service),
        ["rag", "ensure"] if method == "POST" => handle_rag_ensure(project_id, &service, &query),
        ["memory", "status"] => handle_memory_status(project_id, &service),
        ["memory", "runs"] => handle_memory_runs(project_id, &service, query.as_ref()),
        ["memory", "artifacts"] => handle_memory_artifacts(project_id, &service, query.as_ref()),
        ["memory", "metrics"] => handle_memory_metrics(project_id, &service),
        ["memory", "settings"] => handle_memory_settings(project_id, &service),
        ["memory", "clear-reuse"] if method == "POST" => {
            handle_memory_clear_reuse(project_id, &service)
        }
        ["agents", "execute"] if method == "POST" => {
            handle_agents_execute(project_id, &service, body)
        }
        ["investigations"] if method == "GET" => handle_list_investigations(project_id, &service),
        ["investigations"] if method == "POST" => {
            handle_upsert_investigation(project_id, &service, body)
        }
        ["investigations", inv_id] if method == "GET" => {
            handle_get_investigation(project_id, &service, inv_id)
        }
        ["investigations", inv_id] if method == "DELETE" => {
            handle_delete_investigation(project_id, &service, inv_id)
        }
        ["investigations", inv_id, "export"] if method == "GET" => {
            handle_export_investigation(project_id, &service, inv_id)
        }
        ["entity"] => handle_entity(project_id, &service, &query),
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
        ["knowledge", "feedback"] if method == "POST" => {
            handle_knowledge_feedback_apply(project_id, &service, body)
        }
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
        ["impact", "field"] if method == "POST" => handle_field_impact(project_id, &service, body),
        ["analyze", "dead-code"] if method == "POST" => handle_dead_code(project_id, &service),
        ["analyze", "clones"] if method == "POST" => handle_clones(project_id, &service),
        ["programs", program_name, "jobs"] => {
            handle_program_jobs(project_id, &service, program_name)
        }
        ["programs", program_name, "data-flow"] => {
            handle_program_data_flow(project_id, &service, program_name)
        }
        ["entities", kind, name, "annotations"] if method == "GET" => {
            handle_get_annotations(project_id, &service, kind, name)
        }
        ["entities", kind, name, "annotations"] if method == "POST" => {
            handle_post_annotation(project_id, &service, kind, name, body)
        }
        ["datasets", dataset_name, "lineage"] => {
            handle_dataset_lineage(project_id, &service, dataset_name)
        }
        ["dashboard"] => handle_dashboard(project_id, &service),
        ["dependency", "subgraph"] => handle_subgraph(project_id, &service, &query),
        ["program", "intelligence"] => handle_program_intelligence(project_id, &service, &query),
        ["jobs", "explorer"] => handle_jobs_explorer(project_id, &service),
        ["jobs", job_id, "spool"] => {
            let rt = create_runtime();
            let root = service
                .resolve_project(project_id)
                .map_err(|e| e.to_string())?;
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
        ["datasets", dataset_name, "detail"] => {
            handle_dataset_detail(project_id, &service, dataset_name)
        }
        ["datasets", dataset_name, "permissions"] => {
            Ok(create_runtime().dataset_permissions(dataset_name))
        }
        ["build_semantic_ir"] => {
            let snap = service.get_estate(project_id).map_err(|e| e.to_string())?;
            let root = service
                .resolve_project(project_id)
                .map_err(|e| e.to_string())?;
            Ok(build_semantic_ir(&snap, project_id, root.as_path()))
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

fn handle_register(body: Option<Value>) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct RegisterRequest {
        root_path: String,
        name: Option<String>,
    }
    let req: RegisterRequest = serde_json::from_value(body.ok_or("Invalid registration payload")?)
        .map_err(|_| "Invalid registration payload".to_string())?;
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
        let resp = service
            .get_file(project_id, &file_path)
            .map_err(|e| e.to_string())?;
        return serde_json::to_value(resp).map_err(|e| e.to_string());
    }
    if method == "PUT" {
        #[derive(Deserialize)]
        struct SaveFileRequest {
            path: String,
            content: String,
        }
        let req: SaveFileRequest = serde_json::from_value(body.ok_or("Invalid save file payload")?)
            .map_err(|_| "Invalid save file payload".to_string())?;
        let resp = service
            .save_file(project_id, &req.path, &req.content)
            .map_err(|e| e.to_string())?;
        return serde_json::to_value(resp).map_err(|e| e.to_string());
    }
    Err("Method not allowed".to_string())
}

fn handle_estate_status(
    project_id: &str,
    service: &reliq_workspace::WorkspaceService,
) -> Result<Value, String> {
    let job = get_build_job(project_id);
    let root = service
        .resolve_project(project_id)
        .map_err(|e| e.to_string())?;
    let index = ensure_index_cached(service, project_id).map_err(|e| e.to_string())?;
    let store = service
        .get_estate(project_id)
        .ok()
        .or_else(|| load_store_from_disk(&root, &index).map(std::sync::Arc::new));
    let entity_count = store.as_ref().map(|s| s.entities.len()).unwrap_or(0);
    let stats = CacheDb::new(&root).cache_stats();
    Ok(json!({
        "project_id": project_id,
        "entity_count": entity_count,
        "unresolved_dependencies": store.as_ref().map(|s| s.unresolved_dependency_count()),
        "indexed_at": store.as_ref().map(|s| s.built_at.as_str()).filter(|v| !v.is_empty()),
        "cache": stats,
        "built": entity_count > 0,
        "building": job.as_ref().map(|j| j.building).unwrap_or(false),
        "progress_pct": job.as_ref().map(|j| j.progress_pct).unwrap_or(if entity_count > 0 { 100 } else { 0 }),
        "current_file": job.as_ref().map(|j| j.current_file.as_str()).unwrap_or(""),
        "build_error": job.as_ref().map(|j| j.error.as_str()).unwrap_or(""),
    }))
}

fn parse_page_params(query: &Option<HashMap<String, String>>) -> (usize, usize) {
    let offset = query
        .as_ref()
        .and_then(|q| q.get("offset"))
        .and_then(|v| v.parse().ok())
        .unwrap_or(0usize);
    let limit = query
        .as_ref()
        .and_then(|q| q.get("limit"))
        .and_then(|v| v.parse().ok())
        .unwrap_or(100usize)
        .clamp(1, 1000);
    (offset, limit)
}

fn handle_estate_entities(
    project_id: &str,
    service: &reliq_workspace::WorkspaceService,
    query: &Option<HashMap<String, String>>,
) -> Result<Value, String> {
    let (offset, limit) = parse_page_params(query);
    let kind = query
        .as_ref()
        .and_then(|q| q.get("kind"))
        .map(|s| s.as_str())
        .filter(|s| !s.is_empty());
    let snap = service.get_estate(project_id).map_err(|e| e.to_string())?;
    let mut items: Vec<&reliq_workspace::EstateEntity> = snap
        .entities
        .values()
        .filter(|e| kind.map(|k| e.kind == k).unwrap_or(true))
        .collect();
    items.sort_by(|a, b| a.id.cmp(&b.id));
    let total = items.len();
    let page: Vec<Value> = items
        .into_iter()
        .skip(offset)
        .take(limit)
        .map(|e| json!(e))
        .collect();
    let truncated = offset + page.len() < total;
    Ok(json!({
        "items": page,
        "total": total,
        "offset": offset,
        "limit": limit,
        "truncated": truncated,
    }))
}

fn handle_estate_edges(
    project_id: &str,
    service: &reliq_workspace::WorkspaceService,
    query: &Option<HashMap<String, String>>,
) -> Result<Value, String> {
    let (offset, limit) = parse_page_params(query);
    let rel_type = query
        .as_ref()
        .and_then(|q| q.get("rel_type"))
        .map(|s| s.as_str())
        .filter(|s| !s.is_empty());
    let snap = service.get_estate(project_id).map_err(|e| e.to_string())?;
    let mut items: Vec<&reliq_workspace::DependencyEdge> = snap
        .edges
        .iter()
        .filter(|e| rel_type.map(|r| e.rel_type == r).unwrap_or(true))
        .collect();
    items.sort_by(|a, b| {
        a.from_id
            .cmp(&b.from_id)
            .then_with(|| a.to_id.cmp(&b.to_id))
            .then_with(|| a.rel_type.cmp(&b.rel_type))
    });
    let total = items.len();
    let page: Vec<Value> = items
        .into_iter()
        .skip(offset)
        .take(limit)
        .map(|e| json!(e))
        .collect();
    let truncated = offset + page.len() < total;
    Ok(json!({
        "items": page,
        "total": total,
        "offset": offset,
        "limit": limit,
        "truncated": truncated,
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

    let root = service
        .resolve_project(project_id)
        .map_err(|e| e.to_string())?;
    let index = ensure_index_cached(service, project_id).map_err(|e| e.to_string())?;

    if !force && let Some(snap) = load_store_from_disk(&root, &index) {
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

    let pid = project_id.to_string();
    let index_for_rag = index.clone();
    let result = start_estate_build(project_id, &root, index, force, move |snap| {
        let svc = create_service();
        let _ = svc.cache_estate(&pid, snap.clone());
        if let Ok(root_path) = svc.resolve_project(&pid) {
            let idx = ensure_index_cached(&svc, &pid).unwrap_or(index_for_rag.clone());
            let _ = build_lexical_index(&snap, &root_path, &idx);
            if is_embeddings_configured() {
                let _ = embed_index(&root_path, &idx);
            }
        }
    });
    let mut out = result.as_object().cloned().unwrap_or_default();
    out.insert("project_id".to_string(), json!(project_id));
    Ok(Value::Object(out))
}

fn parse_chat_request(
    body: Option<Value>,
) -> (
    String,
    Vec<(String, String)>,
    Option<HashMap<String, String>>,
) {
    #[derive(Deserialize)]
    struct ChatMessage {
        role: String,
        content: String,
    }
    #[derive(Deserialize)]
    struct ChatRequest {
        message: String,
        #[serde(default)]
        history: Vec<ChatMessage>,
        focus: Option<HashMap<String, String>>,
    }
    let req: ChatRequest =
        serde_json::from_value(body.unwrap_or(json!({}))).unwrap_or(ChatRequest {
            message: String::new(),
            history: vec![],
            focus: None,
        });
    let hist: Vec<(String, String)> = req
        .history
        .iter()
        .map(|m| (m.role.clone(), m.content.clone()))
        .collect();
    (req.message, hist, req.focus)
}

fn chat_context(
    project_id: &str,
    service: &reliq_workspace::WorkspaceService,
) -> (
    Option<reliq_workspace::WorkspaceResponse>,
    Option<std::path::PathBuf>,
    Option<reliq_workspace::IndexResult>,
    Option<std::sync::Arc<reliq_workspace::EstateSnapshot>>,
) {
    let _ = ensure_index_cached(service, project_id);
    let ws = service.get_workspace(project_id).ok();
    let root = service.resolve_project(project_id).ok();
    let index = ensure_index_cached(service, project_id).ok();
    let store = service.get_estate(project_id).ok().or_else(|| {
        root.as_ref()
            .and_then(|r| index.as_ref().and_then(|i| load_store_from_disk(r, i)))
            .map(std::sync::Arc::new)
    });
    (ws, root, index, store)
}

/// Attach metadata from the exact estate snapshot supplied to the chat engine.
pub fn append_analysis_metadata(
    sources: &mut Vec<reliq_ai::ChatSource>,
    store: Option<&reliq_workspace::EstateSnapshot>,
) {
    let Some(store) = store.filter(|s| !s.built_at.is_empty()) else {
        return;
    };
    for (label, detail) in [
        (
            "Analyzed index revision",
            store
                .stats
                .get("analyzed_revision")
                .and_then(Value::as_str)
                .unwrap_or("Unavailable for this snapshot")
                .to_string(),
        ),
        ("Index built at", store.built_at.clone()),
        (
            "Unresolved dependencies",
            store.unresolved_dependency_count().to_string(),
        ),
    ] {
        sources.push(reliq_ai::ChatSource {
            kind: "analysis_metadata".into(),
            label: label.into(),
            detail,
            score: None,
        });
    }
}

fn handle_chat(
    project_id: &str,
    service: &reliq_workspace::WorkspaceService,
    body: Option<Value>,
) -> Result<Value, String> {
    let (message, hist, focus) = parse_chat_request(body);
    let (ws, root, index, store) = chat_context(project_id, service);
    let mut resp = chat(
        &message,
        &hist,
        focus.as_ref(),
        ws.as_ref(),
        store.as_deref(),
        root.as_deref(),
        index.as_ref(),
    );
    append_analysis_metadata(&mut resp.sources, store.as_deref());
    Ok(json!({
        "answer": resp.answer,
        "sources": resp.sources,
        "context_preview": resp.context_preview,
        "rag_mode": resp.rag_mode,
        "answer_blocks": resp.answer_blocks,
        "unverifiable_claims": resp.unverifiable_claims,
        "verified_citations": resp.verified_citations,
        "evidence_count": resp.evidence_count,
    }))
}

fn handle_chat_stream(
    project_id: &str,
    service: &reliq_workspace::WorkspaceService,
    body: Option<Value>,
) -> Result<Value, String> {
    let (message, hist, focus) = parse_chat_request(body);
    let (ws, root, index, store) = chat_context(project_id, service);

    let mut stream = chat_stream(
        &message,
        &hist,
        focus.as_ref(),
        ws.as_ref(),
        store.as_deref(),
        root.as_deref(),
        index.as_ref(),
    );
    append_analysis_metadata(&mut stream.sources, store.as_deref());
    let actions = extract_chat_actions(&stream.answer);
    let mut events: Vec<Value> = stream
        .tokens
        .into_iter()
        .map(|token| json!({ "token": token }))
        .collect();
    if events.is_empty() && !stream.answer.is_empty() {
        for (i, word) in stream.answer.split_whitespace().enumerate() {
            let chunk = if i == 0 {
                word.to_string()
            } else {
                format!(" {word}")
            };
            events.push(json!({ "token": chunk }));
        }
    }
    events.push(json!({
        "done": true,
        "sources": stream.sources,
        "actions": actions,
        "rag_mode": stream.rag_mode,
        "answer_blocks": stream.answer_blocks,
        "unverifiable_claims": stream.unverifiable_claims,
        "verified_citations": stream.verified_citations,
        "evidence_count": stream.evidence_count,
    }));
    Ok(json!({ "events": events }))
}

fn handle_rag_status(
    project_id: &str,
    service: &reliq_workspace::WorkspaceService,
) -> Result<Value, String> {
    let root = service
        .resolve_project(project_id)
        .map_err(|e| e.to_string())?;
    let graph_ready = service.get_estate(project_id).is_ok();
    let index = ensure_index_cached(service, project_id).ok();
    Ok(rag_status_for_project(
        project_id,
        &root,
        graph_ready,
        index.as_ref(),
    ))
}

fn handle_rag_ensure(
    project_id: &str,
    service: &reliq_workspace::WorkspaceService,
    query: &Option<HashMap<String, String>>,
) -> Result<Value, String> {
    let force = query
        .as_ref()
        .and_then(|q| q.get("force"))
        .map(|v| v == "true" || v == "1")
        .unwrap_or(false);
    let root = service
        .resolve_project(project_id)
        .map_err(|e| e.to_string())?;
    let snap = service.get_estate(project_id).map_err(|e| e.to_string())?;
    let index = ensure_index_cached(service, project_id).map_err(|e| e.to_string())?;
    let result = ensure_rag_index(project_id, &snap, &root, &index, force);
    Ok(json!({
        "status": result.status,
        "vector_index_built": result.vector_index_built,
        "lexical_index_built": result.lexical_index_built,
        "semantic_index_built": result.semantic_index_built,
        "reason": result.reason,
    }))
}

fn extract_chat_actions(answer: &str) -> Vec<Value> {
    let re = regex::Regex::new(r"\b([A-Z][A-Z0-9]{3,})\b").unwrap();
    let skip: std::collections::HashSet<&str> = [
        "COBOL", "COPY", "JCL", "EXEC", "DATA", "FILE", "THIS", "THAT", "WITH", "FROM",
    ]
    .into_iter()
    .collect();
    let mut actions = Vec::new();
    for cap in re.captures_iter(answer) {
        let name = cap.get(1).map(|m| m.as_str()).unwrap_or("");
        if name.len() >= 4 && !skip.contains(name) {
            actions.push(json!({ "type": "open_program", "name": name }));
        }
    }
    actions.truncate(5);
    actions
}

fn handle_entity(
    project_id: &str,
    service: &reliq_workspace::WorkspaceService,
    query: &Option<HashMap<String, String>>,
) -> Result<Value, String> {
    let kind = query
        .as_ref()
        .and_then(|q| q.get("type").cloned())
        .ok_or("Missing 'type' query parameter")?;
    let name = query
        .as_ref()
        .and_then(|q| q.get("name").cloned())
        .ok_or("Missing 'name' query parameter")?;
    let snap = service.get_estate(project_id).map_err(|e| e.to_string())?;
    let eid = reliq_workspace::entity_id(&kind, &name);
    let Some(ent) = snap.entities.get(&eid) else {
        return Err(format!("Entity not found: {eid}"));
    };
    let deps: Vec<Value> = reliq_workspace::dependencies_of(&snap, &eid)
        .iter()
        .take(50)
        .map(|e| json!(e))
        .collect();
    let dependents: Vec<Value> = reliq_workspace::dependents_of(&snap, &eid)
        .iter()
        .take(50)
        .map(|e| json!(e))
        .collect();
    Ok(json!({
        "entity": ent,
        "dependencies": deps,
        "dependents": dependents,
    }))
}

fn handle_knowledge_inventory(
    project_id: &str,
    service: &reliq_workspace::WorkspaceService,
) -> Result<Value, String> {
    ensure_index_cached(service, project_id).map_err(|e| e.to_string())?;
    let ws = service
        .get_workspace(project_id)
        .map_err(|e| e.to_string())?;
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
        "edge_count": snap.edges.len(),
        "vector_index_built": vector_index_exists(service, project_id),
    }))
}

fn vector_index_exists(service: &reliq_workspace::WorkspaceService, project_id: &str) -> bool {
    let Ok(root) = service.resolve_project(project_id) else {
        return false;
    };
    let path = root.join(".codebase_explorer").join("vector_index.json");
    path.is_file()
}

fn handle_get_ai_settings() -> Result<Value, String> {
    serde_json::to_value(masked_settings()).map_err(|e| e.to_string())
}

fn handle_put_ai_settings(body: Option<Value>) -> Result<Value, String> {
    let update: AiSettingsUpdate =
        serde_json::from_value(body.unwrap_or(json!({}))).map_err(|e| e.to_string())?;
    let settings = merge_settings_update(update)?;
    save_ai_settings(settings)?;
    serde_json::to_value(masked_settings()).map_err(|e| e.to_string())
}

fn handle_test_ai_settings(body: Option<Value>) -> Result<Value, String> {
    let update: AiSettingsUpdate =
        serde_json::from_value(body.unwrap_or(json!({}))).map_err(|e| e.to_string())?;
    let settings = merge_settings_update(update)?;
    test_ai_connection(&settings)?;
    Ok(json!({ "ok": true, "message": "Connection successful" }))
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
    let mut snap = (*service.get_estate(project_id).map_err(|e| e.to_string())?).clone();
    let fb = new_feedback(&req.action, req.payload, &req.note);
    let result = apply_feedback(&mut snap, &fb);
    snap.rebuild_adjacency();
    service
        .persist_estate(project_id, &snap)
        .map_err(|e| e.to_string())?;
    Ok(json!({
        "result": result,
        "feedback": {
            "id": fb.id, "action": fb.action, "payload": fb.payload,
            "created_at": fb.created_at, "note": fb.note
        }
    }))
}

fn handle_search(
    project_id: &str,
    service: &reliq_workspace::WorkspaceService,
    body: Option<Value>,
) -> Result<Value, String> {
    let query = body
        .as_ref()
        .and_then(|b| b.get("query"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let max_results = body
        .as_ref()
        .and_then(|b| b.get("max_results"))
        .and_then(|v| v.as_u64())
        .unwrap_or(10) as usize;
    let snap = service.get_estate(project_id).map_err(|e| e.to_string())?;
    let root = service
        .resolve_project(project_id)
        .map_err(|e| e.to_string())?;
    let index = ensure_index_cached(service, project_id).ok();
    let mut payload = search_business_logic(
        &snap,
        query,
        max_results,
        Some(root.as_path()),
        index.as_ref(),
    );
    if let Some(ref idx) = index {
        let domain = domain_search(query, None, &snap, &root, idx, None);
        if let Some(obj) = payload.as_object_mut() {
            obj.insert(
                "answer_blocks".to_string(),
                serde_json::to_value(&domain.answer_blocks).unwrap_or(json!([])),
            );
            obj.insert("rag_mode".to_string(), json!(domain.bundle.mode.as_str()));
            obj.insert("answer".to_string(), json!(domain.answer_text));
        }
    }
    Ok(wrap_ir(project_id, "search_business_logic", payload))
}

fn handle_entry_points(
    project_id: &str,
    service: &reliq_workspace::WorkspaceService,
    body: Option<Value>,
) -> Result<Value, String> {
    let max_results = body
        .as_ref()
        .and_then(|b| b.get("max_results"))
        .and_then(|v| v.as_u64())
        .unwrap_or(20) as usize;
    let snap = service.get_estate(project_id).map_err(|e| e.to_string())?;
    Ok(wrap_ir(
        project_id,
        "find_entry_points",
        discover_entry_points(&snap, max_results),
    ))
}

fn handle_impact(
    project_id: &str,
    service: &reliq_workspace::WorkspaceService,
    body: Option<Value>,
) -> Result<Value, String> {
    let artifact_type = body
        .as_ref()
        .and_then(|b| b.get("artifact_type"))
        .and_then(|v| v.as_str())
        .unwrap_or("program");
    let artifact_name = body
        .as_ref()
        .and_then(|b| b.get("artifact_name"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let radius = body
        .as_ref()
        .and_then(|b| b.get("radius"))
        .and_then(|v| v.as_u64())
        .unwrap_or(3) as usize;
    let snap = service.get_estate(project_id).map_err(|e| e.to_string())?;
    Ok(wrap_ir(
        project_id,
        "impact_analysis",
        analyze_impact(&snap, artifact_type, artifact_name, radius),
    ))
}

fn handle_field_impact(
    project_id: &str,
    service: &reliq_workspace::WorkspaceService,
    body: Option<Value>,
) -> Result<Value, String> {
    let copybook = body
        .as_ref()
        .and_then(|b| b.get("copybook"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let field = body
        .as_ref()
        .and_then(|b| b.get("field"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let radius = body
        .as_ref()
        .and_then(|b| b.get("radius"))
        .and_then(|v| v.as_u64())
        .unwrap_or(3) as usize;
    if copybook.is_empty() {
        return Err("copybook is required".into());
    }
    let snap = service.get_estate(project_id).map_err(|e| e.to_string())?;
    Ok(wrap_ir(
        project_id,
        "field_impact",
        analyze_field_impact(&snap, copybook, field, radius),
    ))
}

fn handle_dead_code(
    project_id: &str,
    service: &reliq_workspace::WorkspaceService,
) -> Result<Value, String> {
    let snap = service.get_estate(project_id).map_err(|e| e.to_string())?;
    Ok(wrap_ir(project_id, "dead_code", analyze_dead_code(&snap)))
}

fn handle_clones(
    project_id: &str,
    service: &reliq_workspace::WorkspaceService,
) -> Result<Value, String> {
    let snap = service.get_estate(project_id).map_err(|e| e.to_string())?;
    Ok(wrap_ir(
        project_id,
        "clone_detection",
        analyze_clones(&snap),
    ))
}

fn handle_program_jobs(
    project_id: &str,
    service: &reliq_workspace::WorkspaceService,
    program_name: &str,
) -> Result<Value, String> {
    let snap = service.get_estate(project_id).map_err(|e| e.to_string())?;
    let jobs: Vec<Value> = jobs_for_program(&snap, program_name)
        .into_iter()
        .map(|j| {
            json!({
                "id": j.id,
                "kind": j.kind,
                "name": j.name,
                "properties": j.properties,
                "source_files": j.source_files,
            })
        })
        .collect();
    Ok(json!({
        "program": program_name.to_uppercase(),
        "jobs": jobs,
        "count": jobs.len(),
    }))
}

fn handle_program_data_flow(
    project_id: &str,
    service: &reliq_workspace::WorkspaceService,
    program_name: &str,
) -> Result<Value, String> {
    let snap = service.get_estate(project_id).map_err(|e| e.to_string())?;
    Ok(wrap_ir(
        project_id,
        "program_data_flow",
        program_data_flow(&snap, program_name),
    ))
}

fn handle_get_annotations(
    project_id: &str,
    service: &reliq_workspace::WorkspaceService,
    kind: &str,
    name: &str,
) -> Result<Value, String> {
    let snap = service.get_estate(project_id).map_err(|e| e.to_string())?;
    let Some((ent, eid)) = reliq_workspace::resolve_entity(&snap, kind, name) else {
        return Err(format!("Entity not found: {kind}/{name}"));
    };
    let annotations = ent
        .properties
        .get("sme_annotations")
        .cloned()
        .unwrap_or(json!([]));
    Ok(json!({
        "entity_id": eid,
        "kind": ent.kind,
        "name": ent.name,
        "annotations": annotations,
    }))
}

fn handle_post_annotation(
    project_id: &str,
    service: &reliq_workspace::WorkspaceService,
    kind: &str,
    name: &str,
    body: Option<Value>,
) -> Result<Value, String> {
    let text = body
        .as_ref()
        .and_then(|b| b.get("text").or_else(|| b.get("annotation")))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if text.trim().is_empty() {
        return Err("annotation text is required".into());
    }
    let author = body
        .as_ref()
        .and_then(|b| b.get("author"))
        .and_then(|v| v.as_str())
        .unwrap_or("sme")
        .to_string();
    let mut snap = (*service.get_estate(project_id).map_err(|e| e.to_string())?).clone();
    let Some((_ent, eid)) = reliq_workspace::resolve_entity(&snap, kind, name) else {
        return Err(format!("Entity not found: {kind}/{name}"));
    };
    let mut payload = HashMap::new();
    payload.insert("id".into(), json!(eid));
    payload.insert("text".into(), json!(text));
    payload.insert("author".into(), json!(author));
    let fb = new_feedback("annotate", payload, &text);
    let result = apply_feedback(&mut snap, &fb);
    snap.rebuild_adjacency();
    service
        .persist_estate(project_id, &snap)
        .map_err(|e| e.to_string())?;
    Ok(json!({ "result": result, "feedback": {
        "id": fb.id, "action": fb.action, "created_at": fb.created_at, "note": fb.note
    }}))
}

fn handle_external_docs(query: Option<HashMap<String, String>>) -> Result<Value, String> {
    let q = query
        .as_ref()
        .and_then(|m| m.get("q").cloned())
        .unwrap_or_default();
    if q.trim().is_empty() {
        return Err("Missing 'q' query parameter".into());
    }
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    let resp = rt.block_on(reliq_document_ingestion::search_external_docs(&q));
    serde_json::to_value(resp).map_err(|e| e.to_string())
}

fn handle_dataset_lineage(
    project_id: &str,
    service: &reliq_workspace::WorkspaceService,
    dataset_name: &str,
) -> Result<Value, String> {
    let snap = service.get_estate(project_id).map_err(|e| e.to_string())?;
    Ok(dataset_lineage(&snap, dataset_name))
}

fn handle_federated_search(
    query: Option<HashMap<String, String>>,
    body: Option<Value>,
) -> Result<Value, String> {
    let q = query
        .as_ref()
        .and_then(|m| m.get("q").cloned())
        .or_else(|| {
            body.as_ref()
                .and_then(|b| b.get("q").and_then(|v| v.as_str().map(|s| s.to_string())))
        })
        .unwrap_or_default();
    let project_id = query
        .as_ref()
        .and_then(|m| m.get("project_id").cloned())
        .or_else(|| {
            body.as_ref().and_then(|b| {
                b.get("project_id")
                    .and_then(|v| v.as_str().map(|s| s.to_string()))
            })
        })
        .unwrap_or_default();

    let mut results = Vec::new();
    if !project_id.is_empty() && !q.is_empty() {
        let service = create_service();
        if let Ok(snap) = service.get_estate(&project_id) {
            let root = service.resolve_project(&project_id).ok();
            let index = ensure_index_cached(&service, &project_id).ok();
            let payload = search_business_logic(&snap, &q, 20, root.as_deref(), index.as_ref());
            if let Some(arr) = payload.get("results").and_then(|v| v.as_array()) {
                results = arr.clone();
            }
        }
    }

    Ok(json!({
        "repos": [{
            "projectId": project_id,
            "results": results,
        }],
        "note": "federation planned",
        "q": q,
    }))
}

fn handle_dashboard(
    project_id: &str,
    service: &reliq_workspace::WorkspaceService,
) -> Result<Value, String> {
    ensure_index_cached(service, project_id).map_err(|e| e.to_string())?;
    let ws = service
        .get_workspace(project_id)
        .map_err(|e| e.to_string())?;
    let snap = service
        .get_estate(project_id)
        .unwrap_or_else(|_| std::sync::Arc::new(empty_snapshot(&ws.root_path)));
    let qe = EstateQueryEngine::new(&snap);
    let mut by_ext = serde_json::Map::new();
    for ext_stat in &ws.extensions {
        by_ext.insert(ext_stat.ext.clone(), json!(ext_stat.count));
    }
    let mut top_programs: Vec<Value> = snap
        .entities
        .values()
        .filter(|e| e.kind == "program")
        .map(|e| {
            let id = &e.id;
            let fan_in = reliq_workspace::dependents_of(&snap, id).len();
            json!({ "name": e.name, "fan_in": fan_in })
        })
        .collect();
    top_programs.sort_by(|a, b| {
        b.get("fan_in")
            .and_then(|v| v.as_u64())
            .unwrap_or(0)
            .cmp(&a.get("fan_in").and_then(|v| v.as_u64()).unwrap_or(0))
    });
    top_programs.truncate(5);
    Ok(json!({
        "file_count": ws.file_count,
        "extensions": by_ext,
        "estate": snap.stats,
        "inventory": qe.inventory_summary(),
        "cache": ws.cache,
        "top_programs": top_programs
    }))
}

fn handle_subgraph(
    project_id: &str,
    service: &reliq_workspace::WorkspaceService,
    query: &Option<HashMap<String, String>>,
) -> Result<Value, String> {
    let root = service
        .resolve_project(project_id)
        .map_err(|e| e.to_string())?;
    let snap = service.get_estate(project_id).map_err(|e| e.to_string())?;
    let center_name = query
        .as_ref()
        .and_then(|q| q.get("center_name").cloned())
        .unwrap_or_default();
    let center_kind = query
        .as_ref()
        .and_then(|q| q.get("center_kind").cloned())
        .unwrap_or_else(|| "program".to_string());
    let depth = query
        .as_ref()
        .and_then(|q| q.get("depth"))
        .and_then(|v| v.parse().ok())
        .unwrap_or(2usize);
    let max_nodes = query
        .as_ref()
        .and_then(|q| q.get("max_nodes"))
        .and_then(|v| v.parse().ok())
        .unwrap_or(500usize);
    let kind_filter = query.as_ref().and_then(|q| q.get("kind_filter")).map(|kf| {
        kf.split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    });

    if let Some(expand_mode) = query.as_ref().and_then(|q| q.get("expand_mode")) {
        let visible: std::collections::HashSet<String> = query
            .as_ref()
            .and_then(|q| q.get("visible"))
            .map(|v| {
                v.split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default();
        let pinned: std::collections::HashSet<String> = query
            .as_ref()
            .and_then(|q| q.get("pinned"))
            .map(|v| {
                v.split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default();
        let budget = query
            .as_ref()
            .and_then(|q| q.get("budget"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(12usize);
        let projection = query
            .as_ref()
            .and_then(|q| q.get("projection"))
            .map(|s| s.as_str())
            .unwrap_or("guide");
        let expand_from = query
            .as_ref()
            .and_then(|q| q.get("expand_from"))
            .map(|s| s.as_str());
        let mut entry_ids = std::collections::HashSet::new();
        if let Some(entry) = pick_entry_program(&snap) {
            entry_ids.insert(entry);
        }
        return Ok(build_ranked_neighbors(
            &snap,
            root.as_path(),
            &center_kind,
            &center_name,
            expand_mode,
            &visible,
            expand_from,
            projection,
            budget,
            kind_filter,
            &pinned,
            &entry_ids,
        ));
    }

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

fn entity_health(fan_in: usize, fan_out: usize) -> &'static str {
    if fan_in > 8 || fan_out > 12 {
        "critical"
    } else if fan_in > 4 || fan_out > 6 {
        "warning"
    } else {
        "healthy"
    }
}

fn business_purpose_for(kind: &str, name: &str) -> String {
    let upper = name.to_uppercase();
    if kind == "program" {
        if upper.contains("CBACT") {
            return "Card account maintenance — updates customer account balances and transaction history.".to_string();
        }
        if upper.contains("CBTRN") {
            return "Card transaction processing — authorizes and records card payment activity."
                .to_string();
        }
        if upper.contains("COCRD") || upper.contains("CARD") {
            return "Card program logic — supports the AWS CardDemo credit card application."
                .to_string();
        }
        if upper.contains("PAY") {
            return "Payroll and payment batch processing for scheduled financial runs."
                .to_string();
        }
    }
    if kind == "jcl_job" {
        return format!(
            "JCL job {name} — orchestrates batch steps across COBOL programs and datasets."
        );
    }
    format!("Enterprise {kind} {name} in the mainframe estate.")
}

fn handle_program_intelligence(
    project_id: &str,
    service: &reliq_workspace::WorkspaceService,
    query: &Option<HashMap<String, String>>,
) -> Result<Value, String> {
    let name = query
        .as_ref()
        .and_then(|q| q.get("name").cloned())
        .unwrap_or_default();
    let kind = query
        .as_ref()
        .and_then(|q| q.get("kind").cloned())
        .unwrap_or_else(|| "program".to_string());
    let root = service
        .resolve_project(project_id)
        .map_err(|e| e.to_string())?;
    let snap = service.get_estate(project_id).map_err(|e| e.to_string())?;
    let navigator = build_navigator_rich(&snap);

    let Some((ent, entity_id)) = reliq_workspace::resolve_entity(&snap, &kind, &name) else {
        return Ok(json!({
            "entity": null,
            "indexed": false,
            "impact": {
                "dependencies": [],
                "dependents": [],
                "summary": format!("{name} is not in the estate index yet — dependencies cannot be calculated."),
            },
            "risk": "low",
            "dependency_risk": "low",
            "fan_in": 0,
            "fan_out": 0,
            "dependency_count": 0,
            "modified": null,
            "criticality": "—",
            "business_purpose": format!("{name} exists as a source file but has not been indexed as an estate entity."),
            "owner": "—",
            "navigator": navigator,
            "ai_confidence": 0,
            "technical_summary": "Rebuild the estate index from the dashboard to analyze dependencies and flow for this artifact.",
            "ai_summary": format!("{name} was not found in the knowledge graph ({kind}:{name}). Open the source in the editor or trigger an estate rebuild to populate analysis."),
        }));
    };

    let resolved_kind = ent.kind.clone();
    let qe = EstateQueryEngine::new(&snap);
    let fan_in = reliq_workspace::dependents_of(&snap, &entity_id).len();
    let fan_out = reliq_workspace::dependencies_of(&snap, &entity_id).len();
    let risk = if fan_in > 8 || fan_out > 12 {
        "high"
    } else if fan_in > 4 || fan_out > 6 {
        "medium"
    } else {
        "low"
    };
    let impact = qe.impact_of_entity(&resolved_kind, &ent.name);
    let modified = ent.source_files.first().and_then(|sf| {
        let p = root.join(sf);
        let modified = std::fs::metadata(&p).ok()?.modified().ok()?;
        let datetime: chrono::DateTime<chrono::Utc> = modified.into();
        Some(datetime.to_rfc3339())
    });

    let ai_confidence = entity_ai_confidence(ent, fan_in, fan_out);
    let tech_summary = technical_summary(
        ent,
        &resolved_kind,
        &ent.name,
        fan_in,
        fan_out,
        &snap,
        &entity_id,
    );
    let impact_summary = impact.get("summary").and_then(|v| v.as_str()).unwrap_or("");
    let executing_jobs: Vec<Value> = if resolved_kind == "program" {
        jobs_for_program(&snap, &ent.name)
            .into_iter()
            .map(|j| {
                json!({
                    "id": j.id,
                    "name": j.name,
                    "kind": j.kind,
                    "source_files": j.source_files,
                })
            })
            .collect()
    } else {
        vec![]
    };

    let mut parse_warnings: Vec<String> = Vec::new();
    if let Some(arr) = ent
        .properties
        .get("parse_warnings")
        .and_then(|v| v.as_array())
    {
        for v in arr {
            if let Some(s) = v.as_str() {
                parse_warnings.push(s.to_string());
            }
        }
    }
    for sf in &ent.source_files {
        if let Some(rec) = snap.files.get(sf) {
            for w in &rec.parse_warnings {
                if !parse_warnings.contains(w) {
                    parse_warnings.push(w.clone());
                }
            }
        }
    }

    Ok(json!({
        "entity": ent,
        "indexed": true,
        "impact": impact,
        "risk": risk,
        "dependency_risk": risk,
        "fan_in": fan_in,
        "fan_out": fan_out,
        "dependency_count": fan_in + fan_out,
        "modified": modified,
        "criticality": ent.properties.get("criticality").cloned().unwrap_or(json!("standard")),
        "business_purpose": ent
            .properties
            .get("business_purpose")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty() && !s.starts_with("Enterprise program"))
            .map(str::to_string)
            .unwrap_or_else(|| business_purpose_for(&resolved_kind, &ent.name)),
        "owner": ent.properties.get("owner").cloned().unwrap_or(json!("Application Team")),
        "navigator": navigator,
        "ai_confidence": ai_confidence,
        "technical_summary": tech_summary,
        "executing_jobs": executing_jobs,
        "jobs": executing_jobs,
        "parse_warnings": parse_warnings,
        "ai_summary": format!("{} is a {} with {} outbound and {} inbound dependencies. Risk level: {}. {}", ent.name, resolved_kind, fan_out, fan_in, risk, impact_summary)
    }))
}

fn build_navigator_rich(snap: &reliq_workspace::EstateSnapshot) -> Value {
    let mut sections: HashMap<&str, Vec<&reliq_workspace::EstateEntity>> = HashMap::from([
        ("programs", vec![]),
        ("copybooks", vec![]),
        ("jcl", vec![]),
        ("cics", vec![]),
        ("vsam", vec![]),
        ("db2", vec![]),
    ]);
    for ent in snap.entities.values() {
        match ent.kind.as_str() {
            "program" => sections.get_mut("programs").unwrap().push(ent),
            "copybook" => sections.get_mut("copybooks").unwrap().push(ent),
            "jcl_job" | "jcl_proc" => sections.get_mut("jcl").unwrap().push(ent),
            "cics_transaction" | "cics_resource" => sections.get_mut("cics").unwrap().push(ent),
            "table" => sections.get_mut("db2").unwrap().push(ent),
            "file" | "dataset" if ent.name.to_lowercase().contains("vsam") => {
                sections.get_mut("vsam").unwrap().push(ent)
            }
            _ => {}
        }
    }
    let mut navigator = serde_json::Map::new();
    for (key, ents) in sections {
        let mut sorted: Vec<&reliq_workspace::EstateEntity> = ents;
        sorted.sort_by(|a, b| a.name.cmp(&b.name));
        let nav_items: Vec<Value> = sorted
            .into_iter()
            .take(100)
            .map(|e| {
                let fi = reliq_workspace::dependents_of(snap, &e.id).len();
                let fo = reliq_workspace::dependencies_of(snap, &e.id).len();
                json!({
                    "id": e.id,
                    "name": e.name,
                    "kind": e.kind,
                    "dependency_count": fi + fo,
                    "health": entity_health(fi, fo),
                    "owner": e.properties.get("owner").cloned().unwrap_or(json!("—")),
                    "ai_confidence": entity_ai_confidence(e, fi, fo) as f64 / 100.0,
                })
            })
            .collect();
        navigator.insert(key.to_string(), json!(nav_items));
    }
    Value::Object(navigator)
}

fn handle_jobs_explorer(
    project_id: &str,
    service: &reliq_workspace::WorkspaceService,
) -> Result<Value, String> {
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
    // No synthetic fallback: when the estate has no JCL jobs the explorer
    // returns an empty list and the UI shows its "no jobs indexed yet" state
    // rather than a fabricated PAYRUN042 record.
    let jobs: Vec<Value> = jobs_raw
        .iter()
        .enumerate()
        .map(|(i, j)| rt.enrich_job(j, i))
        .collect();
    Ok(json!({
        "jobs": jobs,
        "pipeline": rt.pipeline_counts(&jobs),
        "total": jobs.len(),
        "jes_runtime": if MainframeConfig::from_env().is_some() { "live" } else { "mock" },
    }))
}

fn is_dataset_entity(ent: &reliq_workspace::EstateEntity) -> bool {
    ent.kind == "dataset"
}

fn dataset_library_name(ent: &reliq_workspace::EstateEntity) -> String {
    ent.properties
        .get("library")
        .or(ent.properties.get("ddname"))
        .and_then(|v| v.as_str())
        .map(String::from)
        .unwrap_or_else(|| {
            ent.name
                .split('.')
                .next()
                .filter(|s| !s.is_empty())
                .unwrap_or("Datasets")
                .to_string()
        })
}

fn dataset_edge_json(
    snap: &reliq_workspace::EstateSnapshot,
    edge: &reliq_workspace::DependencyEdge,
    other_id: &str,
) -> Value {
    let ent = snap.entities.get(other_id);
    json!({
        "id": other_id,
        "name": ent.map(|e| e.name.as_str()).unwrap_or(other_id),
        "kind": ent.map(|e| e.kind.as_str()).unwrap_or("unknown"),
        "rel_type": edge.rel_type,
        "source_file": edge.source_file,
        "line": edge.line,
    })
}

fn handle_dataset_detail(
    project_id: &str,
    service: &reliq_workspace::WorkspaceService,
    dataset_name: &str,
) -> Result<Value, String> {
    let snap = service.get_estate(project_id).map_err(|e| e.to_string())?;
    let Some((ent, eid)) = reliq_workspace::resolve_entity(&snap, "dataset", dataset_name) else {
        return Err(format!("Dataset not found: {dataset_name}"));
    };

    let dependents: Vec<Value> = reliq_workspace::dependents_of(&snap, &eid)
        .iter()
        .map(|edge| dataset_edge_json(&snap, edge, &edge.from_id))
        .collect();
    let dependencies: Vec<Value> = reliq_workspace::dependencies_of(&snap, &eid)
        .iter()
        .map(|edge| dataset_edge_json(&snap, edge, &edge.to_id))
        .collect();

    let mut jcl_files: std::collections::HashSet<String> =
        ent.source_files.iter().cloned().collect();
    for edge in reliq_workspace::dependents_of(&snap, &eid) {
        if !edge.source_file.is_empty() {
            jcl_files.insert(edge.source_file.clone());
        }
    }
    for edge in reliq_workspace::dependencies_of(&snap, &eid) {
        if !edge.source_file.is_empty() {
            jcl_files.insert(edge.source_file.clone());
        }
    }
    let mut jcl_files: Vec<String> = jcl_files.into_iter().collect();
    jcl_files.sort();

    let properties: serde_json::Map<String, Value> = ent
        .properties
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    let mut props = properties;
    props.insert("dsn".to_string(), json!(ent.name));
    props.insert("library".to_string(), json!(dataset_library_name(ent)));

    Ok(json!({
        "entity": EstateQueryEngine::entity_to_json(ent),
        "properties": Value::Object(props),
        "dependents": dependents,
        "dependencies": dependencies,
        "jcl_files": jcl_files,
        "usage_count": dependents.len(),
        "local_file": ent.source_files.first(),
    }))
}

fn handle_datasets_explorer(
    project_id: &str,
    service: &reliq_workspace::WorkspaceService,
) -> Result<Value, String> {
    let _ = ensure_index_cached(service, project_id).map_err(|e| e.to_string())?;
    let snap = service.get_estate(project_id).ok();
    let mut tree: HashMap<String, Vec<Value>> = HashMap::new();

    if let Some(ref s) = snap {
        for ent in s.entities.values() {
            if !is_dataset_entity(ent) {
                continue;
            }
            let lib = dataset_library_name(ent);
            tree.entry(lib).or_default().push(json!({
                "id": ent.id,
                "name": ent.name,
                "kind": ent.kind,
                "path": ent.source_files.first(),
                "source_files": ent.source_files,
            }));
        }
    }

    let mut groups: Vec<Value> = tree
        .into_iter()
        .map(|(lib, mut items)| {
            items.sort_by(|a, b| {
                a.get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .cmp(b.get("name").and_then(|v| v.as_str()).unwrap_or(""))
            });
            json!({ "library": lib, "items": items })
        })
        .collect();
    groups.sort_by(|a, b| {
        a.get("library")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .cmp(b.get("library").and_then(|v| v.as_str()).unwrap_or(""))
    });
    let total: usize = groups
        .iter()
        .filter_map(|g| g.get("items").and_then(|v| v.as_array()).map(|a| a.len()))
        .sum();
    Ok(json!({ "groups": groups, "total": total }))
}

fn empty_snapshot(root: &str) -> reliq_workspace::EstateSnapshot {
    reliq_workspace::EstateSnapshot::empty(std::path::Path::new(root))
}
