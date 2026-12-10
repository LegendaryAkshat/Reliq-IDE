mod commands;

use reliq_lib3270_ffi::{AppSession, Lib3270Api, dispatch_terminal, start_screen_polling_loop};
use reliq_logging::init_logging;
use reliq_terminal::{MainframeConfig, set_mainframe_config};
use std::sync::{Arc, Mutex};
use tauri::Manager;
use tracing::info;

#[cfg(feature = "full-local")]
use tauri::Emitter;

#[cfg(feature = "full-local")]
use reliq_workspace::resolve_repo_root;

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
#[cfg(feature = "full-local")]
fn get_repo_root() -> String {
    resolve_repo_root()
}

#[tauri::command]
#[cfg(not(feature = "full-local"))]
fn get_repo_root() -> String {
    String::new()
}

#[tauri::command]
async fn call_codebase_api(
    state: tauri::State<'_, AppSession>,
    method: String,
    path: String,
    query: Option<std::collections::HashMap<String, String>>,
    body: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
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

    #[cfg(feature = "full-local")]
    {
        use reliq_api::dispatch;
        return tauri::async_runtime::spawn_blocking(move || dispatch(method, path, query, body))
            .await
            .map_err(|e| format!("API worker panicked: {e}"))?;
    }

    #[cfg(not(feature = "full-local"))]
    {
        let _ = (method, path, query, body);
        Err(
            "Analysis API is not available in the thin client. Configure a RELIQ Server URL in Settings."
                .into(),
        )
    }
}

#[cfg(feature = "full-local")]
#[derive(serde::Deserialize)]
struct ChatStreamReq {
    project_id: String,
    message: String,
    #[serde(default)]
    history: Vec<ChatMessage>,
    #[serde(default)]
    focus: Option<std::collections::HashMap<String, String>>,
}

#[cfg(feature = "full-local")]
#[derive(serde::Deserialize)]
struct ChatMessage {
    role: String,
    content: String,
}

#[cfg(feature = "full-local")]
fn extract_chat_actions(answer: &str) -> Vec<serde_json::Value> {
    let re = regex::Regex::new(r"\b([A-Z][A-Z0-9]{3,})\b").unwrap_or_else(|_| {
        regex::Regex::new(r"\b(\x00)\b").unwrap()
    });
    let skip: std::collections::HashSet<&str> = [
        "COBOL", "COPY", "JCL", "EXEC", "DATA", "FILE", "THIS", "THAT", "WITH", "FROM",
    ]
    .into_iter()
    .collect();
    let mut actions = Vec::new();
    for cap in re.captures_iter(answer) {
        let name = cap.get(1).map(|m| m.as_str()).unwrap_or("");
        if name.len() >= 4 && !skip.contains(name) {
            actions.push(serde_json::json!({ "type": "open_program", "name": name }));
        }
    }
    actions.truncate(5);
    actions
}

/// True streaming chat (full-local only). Thin client uses HTTP `/chat/stream`.
#[cfg(feature = "full-local")]
#[tauri::command]
async fn chat_stream_events(
    app: tauri::AppHandle,
    req: ChatStreamReq,
) -> Result<serde_json::Value, String> {
    let app_handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        use reliq_ai::chat_stream_with_callback;
        use reliq_api::index_cache::ensure_index_cached;
        use reliq_estate_engine::load_store_from_disk;
        use reliq_workspace::create_service;

        let service = create_service();
        let project_id = req.project_id.clone();

        let _ = ensure_index_cached(&service, &project_id);
        let ws = service.get_workspace(&project_id).ok();
        let root = service.resolve_project(&project_id).ok();
        let index = ensure_index_cached(&service, &project_id).ok();
        let store = service.get_estate(&project_id).ok().or_else(|| {
            root.as_ref()
                .and_then(|r| index.as_ref().and_then(|i| load_store_from_disk(r, i)))
                .map(std::sync::Arc::new)
        });

        let hist: Vec<(String, String)> = req
            .history
            .iter()
            .map(|m| (m.role.clone(), m.content.clone()))
            .collect();

        let emit_handle = app_handle.clone();
        let mut emit_token = move |_idx: usize, token: &str| {
            let _ = emit_handle.emit(
                "chat://token",
                serde_json::json!({ "token": token }),
            );
        };

        let mut stream = chat_stream_with_callback(
            &req.message,
            &hist,
            req.focus.as_ref(),
            ws.as_ref(),
            store.as_deref(),
            root.as_deref(),
            index.as_ref(),
            &mut emit_token,
        );

        reliq_api::router::append_analysis_metadata(&mut stream.sources, store.as_deref());
        let actions = extract_chat_actions(&stream.answer);
        let _ = app_handle.emit(
            "chat://done",
            serde_json::json!({
                "done": true,
                "sources": stream.sources,
                "actions": actions,
                "rag_mode": stream.rag_mode,
                "answer_blocks": stream.answer_blocks,
                "unverifiable_claims": stream.unverifiable_claims,
                "verified_citations": stream.verified_citations,
                "evidence_count": stream.evidence_count,
            }),
        );

        let mut events: Vec<serde_json::Value> = stream
            .tokens
            .into_iter()
            .map(|t| serde_json::json!({ "token": t }))
            .collect();
        if events.is_empty() && !stream.answer.is_empty() {
            for (i, word) in stream.answer.split_whitespace().enumerate() {
                let chunk = if i == 0 {
                    word.to_string()
                } else {
                    format!(" {word}")
                };
                events.push(serde_json::json!({ "token": chunk }));
            }
        }
        events.push(serde_json::json!({
            "done": true,
            "sources": stream.sources,
            "actions": actions,
            "rag_mode": stream.rag_mode,
            "answer_blocks": stream.answer_blocks,
            "unverifiable_claims": stream.unverifiable_claims,
            "verified_citations": stream.verified_citations,
            "evidence_count": stream.evidence_count,
        }));
        Ok(serde_json::json!({ "events": events }))
    })
    .await
    .map_err(|e| format!("Chat stream worker panicked: {e}"))?
}

#[cfg(not(feature = "full-local"))]
#[derive(serde::Deserialize)]
struct ChatStreamReq {
    #[allow(dead_code)]
    project_id: String,
    #[allow(dead_code)]
    message: String,
}

#[cfg(not(feature = "full-local"))]
#[tauri::command]
async fn chat_stream_events(_req: ChatStreamReq) -> Result<serde_json::Value, String> {
    Err("Live chat streaming requires full-local mode or a configured RELIQ Server.".into())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    use reliq_config::load_config;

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

    let builder = tauri::Builder::default()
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
            chat_stream_events,
            commands::display_cache::display_cache_put,
            commands::display_cache::display_cache_get,
            commands::display_cache::display_cache_list,
            commands::display_cache::display_cache_clear_project,
            reliq_lib3270_ffi::commands::connect_mainframe,
            reliq_lib3270_ffi::commands::handle_xterm_key,
        ]);

    builder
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

fn resolve_environment() -> reliq_config::Environment {
    match std::env::var("RELIQ_ENV")
        .ok()
        .and_then(|value| reliq_config::Environment::parse(&value))
    {
        Some(environment) => environment,
        None => reliq_config::Environment::Development,
    }
}
