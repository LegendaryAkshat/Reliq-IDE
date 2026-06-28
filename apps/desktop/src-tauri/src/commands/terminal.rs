use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct TerminalStatusResponse {
    pub status: String,
    pub session_count: u32,
}

/// Returns the current terminal service status.
#[tauri::command]
pub fn get_terminal_status() -> TerminalStatusResponse {
    let service = reliq_terminal::create_service();
    TerminalStatusResponse {
        status: service.status().to_string(),
        session_count: 0,
    }
}

/// Returns a placeholder list of terminal sessions.
#[tauri::command]
pub fn list_terminal_sessions() -> Vec<String> {
    Vec::new()
}
