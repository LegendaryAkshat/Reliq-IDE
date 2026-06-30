use reliq_core::platform_version;
use reliq_config::hardware_limits;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct DiagnosticsResponse {
    pub platform_version: String,
    pub rust_edition: String,
    pub services: ServiceDiagnostics,
    pub hardware: reliq_config::HardwareLimits,
}

#[derive(Debug, Serialize)]
pub struct ServiceDiagnostics {
    pub terminal: String,
    pub jobs: String,
    pub datasets: String,
    pub workspace: String,
}

/// Returns platform diagnostics information.
#[tauri::command]
pub fn get_diagnostics() -> DiagnosticsResponse {
    let version = platform_version();
    DiagnosticsResponse {
        platform_version: version.to_display_string(),
        rust_edition: String::from("2024"),
        services: ServiceDiagnostics {
            terminal: reliq_terminal::create_service().status().to_string(),
            jobs: reliq_jobs::create_service().status().to_string(),
            datasets: reliq_datasets::create_service().status().to_string(),
            workspace: reliq_workspace::create_service().status().to_string(),
        },
        hardware: hardware_limits().clone(),
    }
}

/// Returns a health check status for the application.
#[tauri::command]
pub fn health_check() -> String {
    String::from("healthy")
}
