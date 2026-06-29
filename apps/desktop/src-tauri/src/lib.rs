mod commands;

use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use reliq_config::{load_config, Environment};
use reliq_logging::init_logging;
use tauri::Manager;
use tracing::{info, warn};

static BACKEND: Mutex<Option<Child>> = Mutex::new(None);

#[tauri::command]
fn get_repo_root() -> String {
    let mut path = std::env::current_exe().unwrap_or_default();
    for _ in 0..8 {
        if path.join("api").join("server.py").exists() {
            return path.to_string_lossy().into_owned();
        }
        if path.join("AI_Code_Analyzer").join("api").join("server.py").exists() {
            return path.join("AI_Code_Analyzer").to_string_lossy().into_owned();
        }
        if !path.pop() {
            break;
        }
    }
    "..".to_string()
}

fn spawn_backend(repo: &PathBuf) -> Result<(), String> {
    let child = Command::new("python")
        .args([
            "-m",
            "uvicorn",
            "api.server:app",
            "--host",
            "127.0.0.1",
            "--port",
            "8787",
        ])
        .current_dir(repo)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Failed to start Python backend: {e}"))?;
    *BACKEND.lock().unwrap() = Some(child);
    Ok(())
}

#[tauri::command]
async fn call_codebase_api(
    method: String,
    path: String,
    query: Option<std::collections::HashMap<String, String>>,
    body: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let client = reqwest::Client::new();
    let mut url = format!("http://127.0.0.1:8787{}", path);
    if let Some(q) = query {
        if !q.is_empty() {
            let serialized = serde_urlencoded::to_string(&q)
                .map_err(|e| format!("Failed to serialize query params: {e}"))?;
            if !serialized.is_empty() {
                url = format!("{}?{}", url, serialized);
            }
        }
    }
    
    let mut builder = match method.as_str() {
        "POST" => client.post(&url),
        "PUT" => client.put(&url),
        "DELETE" => client.delete(&url),
        _ => client.get(&url),
    };
    
    if let Some(b) = body {
        builder = builder.json(&b);
    }
    
    let res = builder.send().await.map_err(|e| e.to_string())?;
    let status = res.status();
    let text = res.text().await.map_err(|e| e.to_string())?;
    
    if !status.is_success() {
        return Err(format!("Backend error ({}): {}", status, text));
    }
    
    let parsed: serde_json::Value = serde_json::from_str(&text)
        .unwrap_or(serde_json::Value::String(text));
    Ok(parsed)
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
            info!("RELIQ application setup complete");
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_title("RELIQ — Engineering the Future of Legacy Systems");
            }
            let repo = PathBuf::from(get_repo_root());
            if let Err(e) = spawn_backend(&repo) {
                warn!("Could not spawn backend automatically: {}. Ensure it runs manually on port 8787.", e);
            } else {
                info!("Python backend spawned successfully at {:?}", repo);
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
