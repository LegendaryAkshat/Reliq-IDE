use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct WorkspaceStatusResponse {
    pub status: String,
    pub workspace_name: String,
}

/// Returns the current workspace service status.
#[tauri::command]
pub fn get_workspace_status() -> WorkspaceStatusResponse {
    let service = reliq_workspace::create_service();
    WorkspaceStatusResponse {
        status: service.status().to_string(),
        workspace_name: String::from("default"),
    }
}

/// Returns a placeholder list of workspaces.
#[tauri::command]
pub fn list_workspaces() -> Vec<String> {
    vec![String::from("default")]
}
