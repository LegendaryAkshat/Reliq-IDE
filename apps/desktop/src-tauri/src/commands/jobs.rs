use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct JobStatusResponse {
    pub status: String,
    pub active_jobs: u32,
}

/// Returns the current jobs service status.
#[tauri::command]
pub fn get_jobs_status() -> JobStatusResponse {
    let service = reliq_jobs::create_service();
    JobStatusResponse {
        status: service.status().to_string(),
        active_jobs: 0,
    }
}

/// Returns a placeholder list of background jobs.
#[tauri::command]
pub fn list_jobs() -> Vec<String> {
    Vec::new()
}
