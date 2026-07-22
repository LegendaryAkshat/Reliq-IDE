//! Investigation persistence and markdown dossier export routes.

use reliq_cache_db::{CacheDb, InvestigationRecord};
use reliq_workspace::WorkspaceService;
use serde::Deserialize;
use serde_json::{Value, json};

fn cache_for_project(service: &WorkspaceService, project_id: &str) -> Result<CacheDb, String> {
    let root = service
        .resolve_project(project_id)
        .map_err(|e| e.to_string())?;
    Ok(CacheDb::new(&root))
}

fn new_investigation_id() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let t = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("inv-{:x}", t)
}

#[derive(Deserialize)]
struct UpsertBody {
    id: Option<String>,
    title: Option<String>,
    #[serde(default)]
    query: String,
    #[serde(default)]
    narrative: String,
    #[serde(default)]
    messages: Value,
    #[serde(default)]
    sources: Value,
    #[serde(default)]
    answer_blocks: Value,
    #[serde(default)]
    unverifiable_claims: Value,
    #[serde(default)]
    evidence_count: i64,
    #[serde(default)]
    agent_artifacts: Value,
    fingerprint: Option<String>,
}

pub fn handle_list_investigations(
    project_id: &str,
    service: &WorkspaceService,
) -> Result<Value, String> {
    let db = cache_for_project(service, project_id)?;
    let items = db.list_investigations()?;
    Ok(json!({ "investigations": items }))
}

pub fn handle_get_investigation(
    project_id: &str,
    service: &WorkspaceService,
    inv_id: &str,
) -> Result<Value, String> {
    let db = cache_for_project(service, project_id)?;
    match db.get_investigation(inv_id)? {
        Some(rec) => serde_json::to_value(rec).map_err(|e| e.to_string()),
        None => Err(format!("Investigation not found: {inv_id}")),
    }
}

pub fn handle_upsert_investigation(
    project_id: &str,
    service: &WorkspaceService,
    body: Option<Value>,
) -> Result<Value, String> {
    let req: UpsertBody = serde_json::from_value(body.unwrap_or(json!({})))
        .map_err(|e| format!("Invalid investigation payload: {e}"))?;
    let id = req
        .id
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(new_investigation_id);
    let title = req
        .title
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| {
            let q = req.query.trim();
            if q.is_empty() {
                "Untitled investigation".to_string()
            } else {
                q.chars().take(72).collect()
            }
        });
    let record = InvestigationRecord {
        id,
        title,
        query: req.query,
        narrative: req.narrative,
        messages: if req.messages.is_null() {
            json!([])
        } else {
            req.messages
        },
        sources: if req.sources.is_null() {
            json!([])
        } else {
            req.sources
        },
        answer_blocks: if req.answer_blocks.is_null() {
            json!([])
        } else {
            req.answer_blocks
        },
        unverifiable_claims: if req.unverifiable_claims.is_null() {
            json!([])
        } else {
            req.unverifiable_claims
        },
        evidence_count: req.evidence_count,
        agent_artifacts: if req.agent_artifacts.is_null() {
            json!([])
        } else {
            req.agent_artifacts
        },
        created_at: String::new(),
        updated_at: String::new(),
        fingerprint: req.fingerprint.filter(|s| !s.is_empty()),
    };
    let db = cache_for_project(service, project_id)?;
    let saved = db.upsert_investigation(&record)?;
    serde_json::to_value(saved).map_err(|e| e.to_string())
}

pub fn handle_delete_investigation(
    project_id: &str,
    service: &WorkspaceService,
    inv_id: &str,
) -> Result<Value, String> {
    let db = cache_for_project(service, project_id)?;
    let deleted = db.delete_investigation(inv_id)?;
    if !deleted {
        return Err(format!("Investigation not found: {inv_id}"));
    }
    Ok(json!({ "deleted": true, "id": inv_id }))
}

pub fn handle_export_investigation(
    project_id: &str,
    service: &WorkspaceService,
    inv_id: &str,
) -> Result<Value, String> {
    let db = cache_for_project(service, project_id)?;
    match db.export_investigation_markdown(inv_id)? {
        Some((markdown, filename)) => Ok(json!({ "markdown": markdown, "filename": filename })),
        None => Err(format!("Investigation not found: {inv_id}")),
    }
}
