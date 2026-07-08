use reliq_config::hardware_limits;
use reliq_core::platform_version;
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
            workspace: workspace_service_status(),
        },
        hardware: hardware_limits().clone(),
    }
}

fn workspace_service_status() -> String {
    #[cfg(feature = "full-local")]
    {
        return reliq_workspace::create_service().status().to_string();
    }
    #[cfg(not(feature = "full-local"))]
    {
        String::from("remote")
    }
}

/// Returns a health check status for the application.
#[tauri::command]
pub fn health_check() -> String {
    String::from("healthy")
}
