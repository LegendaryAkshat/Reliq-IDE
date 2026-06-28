use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct DatasetStatusResponse {
    pub status: String,
    pub dataset_count: u32,
}

/// Returns the current datasets service status.
#[tauri::command]
pub fn get_datasets_status() -> DatasetStatusResponse {
    let service = reliq_datasets::create_service();
    DatasetStatusResponse {
        status: service.status().to_string(),
        dataset_count: 0,
    }
}

/// Returns a placeholder list of datasets.
#[tauri::command]
pub fn list_datasets() -> Vec<String> {
    Vec::new()
}
