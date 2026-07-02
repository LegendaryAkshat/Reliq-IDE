mod commands;

use reliq_api::dispatch;
use reliq_config::{load_config, Environment};
use reliq_logging::init_logging;
use reliq_terminal::resolve_s3270_binary;
use reliq_workspace::resolve_repo_root;
use std::path::PathBuf;
use tauri::path::BaseDirectory;
use tauri::Manager;
use tracing::info;

#[tauri::command]
fn get_repo_root() -> String {
    resolve_repo_root()
}

#[tauri::command]
async fn call_codebase_api(
    method: String,
    path: String,
    query: Option<std::collections::HashMap<String, String>>,
    body: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || dispatch(method, path, query, body))
        .await
        .map_err(|e| format!("API worker panicked: {e}"))?
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let environment = resolve_environment();
    let config = match load_config(environment) {
        Ok(config) => config,
        Err(error) => {
            eprintln!("Failed to load configuration: {error}");
            std::process::exit(1);
        }
    };

    if let Err(error) = init_logging(&config.logging) {
        eprintln!("Failed to initialize logging: {error}");
        std::process::exit(1);
    }

    info!(
        environment = config.environment.as_str(),
        "Starting RELIQ desktop application"
    );

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::terminal::get_terminal_status,
            commands::terminal::list_terminal_sessions,
            commands::jobs::get_jobs_status,
            commands::jobs::list_jobs,
            commands::datasets::get_datasets_status,
            commands::datasets::list_datasets,
            commands::workspace::get_workspace_status,
            commands::workspace::list_workspaces,
            commands::settings::get_settings,
            commands::diagnostics::get_diagnostics,
            commands::diagnostics::health_check,
            close_splashscreen,
            get_repo_root,
            call_codebase_api,
        ])
        .setup(|app| {
            init_bundled_s3270(app);
            info!("RELIQ application setup complete");
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_title("Reliq — Engineering the Future of Legacy Systems");
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .map_err(|error| {
            eprintln!("Application runtime error: {error}");
            error
        })
        .ok();
}

#[tauri::command]
fn close_splashscreen(window: tauri::WebviewWindow) {
    if let Some(main_window) = window.get_webview_window("main") {
        let _ = main_window.show();
        let _ = main_window.set_focus();
    }
    let _ = window.close();
}

fn resolve_environment() -> Environment {
    match std::env::var("RELIQ_ENV").ok().and_then(|value| Environment::from_str(&value)) {
        Some(environment) => environment,
        None => Environment::Development,
    }
}

/// Point the terminal backend at the bundled s3270 sidecar (or workspace copy in dev).
fn init_bundled_s3270(app: &tauri::App) {
    if std::env::var("RELIQ_S3270_BIN").is_ok() {
        info!("RELIQ_S3270_BIN already set — leaving unchanged");
        return;
    }

    let mut candidates: Vec<PathBuf> = Vec::new();
    for rel in [
        "binaries/s3270-x86_64-pc-windows-msvc.exe",
        "s3270-x86_64-pc-windows-msvc.exe",
        "s3270.exe",
    ] {
        if let Ok(path) = app.path().resolve(rel, BaseDirectory::Resource) {
            candidates.push(path);
        }
    }
    if let Ok(path) = resolve_s3270_binary() {
        candidates.push(path);
    }

    for path in candidates {
        if path.is_file() {
            info!(path = %path.display(), "Using bundled s3270 for TN3270");
            // SAFETY: called once during app setup before other threads read this env var.
            unsafe {
                std::env::set_var("RELIQ_S3270_BIN", path.to_string_lossy().to_string());
            }
            return;
        }
    }

    tracing::warn!("s3270 binary not found — terminal connect will fail until RELIQ_S3270_BIN is set");
}
