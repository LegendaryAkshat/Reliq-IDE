//! Memory and agent execution routes for the desktop IDE bridge.

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

use reliq_agents::config::RuntimeConfig;
use reliq_agents::coordinator::ExecutionCoordinator;
use reliq_agents::registry::AgentRegistry;
use reliq_agents::runtime::ExecutionState;
use reliq_ai::agent_llm_provider;
use reliq_config::{ensure_dir, project_data_dir};
use reliq_memory::MemoryService;
use reliq_planner::graph::{DependencyGraph, NodeId};
use reliq_planner::plan::ExecutionPlan;
use reliq_planner::task::{AgentCapability, ExecutionTask, ExecutionTaskMode, PlannedTask};
use reliq_workspace::WorkspaceService;
use serde::Deserialize;
use serde_json::{Value, json};

static MEMORY_CACHE: OnceLock<Mutex<HashMap<String, Arc<MemoryService>>>> = OnceLock::new();

fn memory_cache() -> &'static Mutex<HashMap<String, Arc<MemoryService>>> {
    MEMORY_CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn memory_db_path(service: &WorkspaceService, project_id: &str) -> Result<PathBuf, String> {
    let root = service
        .resolve_project(project_id)
        .map_err(|e| e.to_string())?;
    let data_dir = project_data_dir(&root);
    ensure_dir(&data_dir).map_err(|e| e.to_string())?;
    Ok(data_dir.join("memory.db"))
}

pub fn memory_for_project(
    service: &WorkspaceService,
    project_id: &str,
) -> Result<Arc<MemoryService>, String> {
    let mut cache = memory_cache().lock().expect("memory cache mutex poisoned");
    if let Some(existing) = cache.get(project_id) {
        return Ok(Arc::clone(existing));
    }
    let path = memory_db_path(service, project_id)?;
    let mem = Arc::new(MemoryService::open_file(&path).map_err(|e| e.to_string())?);
    cache.insert(project_id.to_string(), Arc::clone(&mem));
    Ok(mem)
}

pub fn memory_migration_version() -> u32 {
    2
}

pub fn handle_memory_status(project_id: &str, service: &WorkspaceService) -> Result<Value, String> {
    let memory = memory_for_project(service, project_id)?;
    let status = memory.status().map_err(|e| e.to_string())?;
    serde_json::to_value(status).map_err(|e| e.to_string())
}

pub fn handle_memory_runs(
    project_id: &str,
    service: &WorkspaceService,
    query: Option<&HashMap<String, String>>,
) -> Result<Value, String> {
    let limit = query
        .and_then(|q| q.get("limit"))
        .and_then(|v| v.parse().ok())
        .unwrap_or(50);
    let memory = memory_for_project(service, project_id)?;
    let runs = memory.list_runs(limit).map_err(|e| e.to_string())?;
    Ok(json!({ "runs": runs }))
}

pub fn handle_memory_artifacts(
    project_id: &str,
    service: &WorkspaceService,
    query: Option<&HashMap<String, String>>,
) -> Result<Value, String> {
    let limit = query
        .and_then(|q| q.get("limit"))
        .and_then(|v| v.parse().ok())
        .unwrap_or(100);
    let search = query.and_then(|q| q.get("q").cloned());
    let memory = memory_for_project(service, project_id)?;
    let artifacts = memory
        .list_artifacts(limit, search.as_deref())
        .map_err(|e| e.to_string())?;
    Ok(json!({ "artifacts": artifacts }))
}

pub fn handle_memory_metrics(
    project_id: &str,
    service: &WorkspaceService,
) -> Result<Value, String> {
    let memory = memory_for_project(service, project_id)?;
    let status = memory.status().map_err(|e| e.to_string())?;
    let last = memory.last_execution_metrics().unwrap_or_default();
    Ok(json!({
        "reuse": last,
        "totals": {
            "runs": status.run_count,
            "artifacts": status.artifact_count,
            "reuse_entries": status.reuse_entry_count,
        }
    }))
}

pub fn handle_memory_clear_reuse(
    project_id: &str,
    service: &WorkspaceService,
) -> Result<Value, String> {
    let memory = memory_for_project(service, project_id)?;
    let deleted = memory.clear_reuse_cache().map_err(|e| e.to_string())?;
    Ok(json!({ "cleared": deleted }))
}

#[derive(Deserialize)]
struct ExecuteRequest {
    capability: String,
    #[serde(default)]
    input: Value,
    #[serde(default)]
    query: String,
}

fn parse_capability(raw: &str) -> Result<AgentCapability, String> {
    match raw.to_lowercase().as_str() {
        "explain" => Ok(AgentCapability::Explain),
        "businessruleextraction" | "business_rule_extraction" | "business_rules" => {
            Ok(AgentCapability::BusinessRuleExtraction)
        }
        "trace" | "requirement_trace" => Ok(AgentCapability::Trace),
        "dependencyanalysis" | "dependency_analysis" | "dependency" => {
            Ok(AgentCapability::DependencyAnalysis)
        }
        "impact" | "impact_analysis" => Ok(AgentCapability::Impact),
        "rootcause" | "root_cause" => Ok(AgentCapability::RootCause),
        "modernization" => Ok(AgentCapability::Modernization),
        other => Ok(AgentCapability::Custom(other.to_string())),
    }
}

fn build_single_task_plan(capability: AgentCapability) -> ExecutionPlan {
    let node = NodeId::from("task1");
    let mut graph = DependencyGraph::new();
    graph.nodes.insert(node.clone());
    let mut tasks = BTreeMap::new();
    tasks.insert(
        node.clone(),
        PlannedTask {
            task_id: node.clone(),
            task: ExecutionTask {
                name: "task1".into(),
                description: None,
            },
            capability,
            mode: ExecutionTaskMode::Execute,
            fingerprint: None,
        },
    );
    ExecutionPlan::new(graph, vec![node], tasks)
}

pub fn handle_agents_execute(
    project_id: &str,
    service: &WorkspaceService,
    body: Option<Value>,
) -> Result<Value, String> {
    let req: ExecuteRequest =
        serde_json::from_value(body.unwrap_or(json!({}))).map_err(|e| e.to_string())?;
    let capability = parse_capability(&req.capability)?;
    let mut input = req.input;
    if input.is_null() || input.as_object().is_some_and(|o| o.is_empty()) {
        input = json!({ "query": req.query });
    } else if !req.query.is_empty()
        && let Some(obj) = input.as_object_mut()
    {
        obj.entry("query".to_string()).or_insert(json!(req.query));
    }

    let memory = memory_for_project(service, project_id)?;
    let mut registry = AgentRegistry::new();
    registry.register_builtin_specialists();
    let registry = Arc::new(registry);
    let provider = agent_llm_provider();
    let plan = build_single_task_plan(capability);

    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;

    let coord_result = rt
        .block_on(ExecutionCoordinator::execute(
            plan,
            &input,
            memory,
            registry,
            provider,
            RuntimeConfig::default(),
        ))
        .map_err(|e| e.to_string())?;

    let result = coord_result.result;
    let reuse = coord_result.reuse_report;
    let artifact_keys: Vec<String> = result.artifacts.iter().map(|(k, _)| k.clone()).collect();
    let mut artifacts_out = serde_json::Map::new();
    for (key, art) in result.artifacts.iter() {
        artifacts_out.insert(key.clone(), art.content.clone());
    }

    Ok(json!({
        "state": format!("{:?}", result.state),
        "completed": result.state == ExecutionState::Completed,
        "execution_id": result.manifest.execution_id.to_string(),
        "artifact_keys": artifact_keys,
        "artifacts": Value::Object(artifacts_out),
        "reuse": {
            "tasks_reused": reuse.tasks_reused,
            "tasks_executed": reuse.tasks_executed,
            "tasks_skipped": reuse.tasks_skipped,
            "fingerprint_misses": reuse.fingerprint_misses,
            "lookup_latency_ms": reuse.lookup_latency_ms,
        },
        "metrics": {
            "cache_hits": result.metrics.reuse.cache_hits,
            "artifacts_loaded": result.metrics.reuse.artifacts_loaded,
            "stages_executed": result.metrics.execution.stages_executed,
        }
    }))
}

pub fn handle_memory_settings(
    project_id: &str,
    service: &WorkspaceService,
) -> Result<Value, String> {
    let path = memory_db_path(service, project_id)?;
    Ok(json!({
        "db_path": path.display().to_string(),
        "reuse_enabled": true,
    }))
}
