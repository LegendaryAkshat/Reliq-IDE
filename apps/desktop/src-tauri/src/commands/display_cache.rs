use reliq_display_cache::open_default;
use serde_json::Value;

#[tauri::command]
pub fn display_cache_put(
    project_id: String,
    cache_key: String,
    payload: Value,
) -> Result<(), String> {
    let store = open_default().map_err(|e| e.to_string())?;
    store
        .put(&project_id, &cache_key, &payload)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn display_cache_get(project_id: String, cache_key: String) -> Result<Value, String> {
    let store = open_default().map_err(|e| e.to_string())?;
    store.get(&project_id, &cache_key).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn display_cache_list(
    project_id: String,
) -> Result<Vec<reliq_display_cache::SnapshotMeta>, String> {
    let store = open_default().map_err(|e| e.to_string())?;
    store.list(&project_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn display_cache_clear_project(project_id: String) -> Result<usize, String> {
    let store = open_default().map_err(|e| e.to_string())?;
    store
        .delete_project(&project_id)
        .map_err(|e| e.to_string())
}
