mod commands;

use reliq_config::{load_config, Environment};
use reliq_logging::init_logging;
use tauri::Manager;
use tracing::info;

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
        ])
        .setup(|app| {
            info!("RELIQ application setup complete");
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_title("RELIQ — Engineering the Future of Legacy Systems");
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
