mod commands;

use reliq_api::dispatch;
use reliq_config::{Environment, load_config};
use reliq_lib3270_ffi::{AppSession, Lib3270Api, dispatch_terminal, start_screen_polling_loop};
use reliq_logging::init_logging;
use reliq_terminal::{MainframeConfig, set_mainframe_config};
use reliq_workspace::resolve_repo_root;
use std::sync::{Arc, Mutex};
use tauri::Manager;
use tracing::info;

fn is_lib3270_terminal_action(action: &str) -> bool {
    matches!(
        action,
        "connect"
            | "disconnect"
            | "status"
            | "logon"
            | "screen"
            | "input"
            | "cursor"
            | "aid"
            | "send"
            | "send-fields"
    ) || action.starts_with("debug")
}

fn apply_mainframe_config_from_connect_body(body: &Option<serde_json::Value>) {
    #[derive(serde::Deserialize)]
    struct ConnectReq {
        host: String,
        port: u16,
        user: String,
        password: Option<String>,
        ftp_port: Option<u16>,
    }

    let Some(body) = body else { return };
    let Ok(req) = serde_json::from_value::<ConnectReq>(body.clone()) else {
        return;
    };

    set_mainframe_config(MainframeConfig {
        host: req.host,
        tn3270_port: req.port,
        ftp_port: req.ftp_port.unwrap_or(2121),
        user: req.user,
        password: req.password.unwrap_or_default(),
    });
}

#[tauri::command]
fn get_repo_root() -> String {
    resolve_repo_root()
}

#[tauri::command]
async fn call_codebase_api(
    state: tauri::State<'_, AppSession>,
    method: String,
    path: String,
    query: Option<std::collections::HashMap<String, String>>,
    body: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    // TN3270 screen/session routes use lib3270; FTP and other terminal helpers use in-process API.
    let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
    if parts.first().copied() == Some("terminal") {
        let action = parts[1..].join("/");
        if is_lib3270_terminal_action(&action) {
            if action == "connect" {
                apply_mainframe_config_from_connect_body(&body);
            }
            let session = state.inner().clone();
            return tauri::async_runtime::spawn_blocking(move || {
                dispatch_terminal(&session, &action, body)
            })
            .await
            .map_err(|e| format!("Terminal worker panicked: {e}"))?;
        }
    }

    // All other routes go to the in-process Rust API router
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

    // Initialize FFI API Table and state
    let api = match Lib3270Api::load() {
        Ok(api) => Arc::new(api),
        Err(e) => {
            eprintln!("Failed to load lib3270 FFI library: {e}");
            std::process::exit(1);
        }
    };
    let app_session = AppSession {
        ffi_lock: Arc::new(Mutex::new(())),
        session: Arc::new(Mutex::new(None)),
        api,
        host: Arc::new(Mutex::new("127.0.0.1".to_string())),
        user: Arc::new(Mutex::new(String::new())),
        password: Arc::new(Mutex::new(String::new())),
    };

    tauri::Builder::default()
        .manage(app_session)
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
            reliq_lib3270_ffi::commands::connect_mainframe,
            reliq_lib3270_ffi::commands::handle_xterm_key,
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            start_screen_polling_loop(handle);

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
    match std::env::var("RELIQ_ENV")
        .ok()
        .and_then(|value| Environment::parse(&value))
    {
        Some(environment) => environment,
        None => Environment::Development,
    }
}
