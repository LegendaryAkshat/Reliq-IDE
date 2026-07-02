use std::sync::{Mutex, OnceLock};

use serde::Deserialize;
use serde_json::{json, Value};

use crate::connection::{get_config, update_from_connect, MainframeConfig};
use crate::ftp::MainframeFtp;
use crate::tn3270::{Screen3270, Tn3270Client, COLS, ROWS};

struct LiveSession {
    config: MainframeConfig,
    client: Tn3270Client,
    ftp_ready: bool,
}

static LIVE_SESSION: OnceLock<Mutex<Option<LiveSession>>> = OnceLock::new();

fn session_lock() -> &'static Mutex<Option<LiveSession>> {
    LIVE_SESSION.get_or_init(|| Mutex::new(None))
}

fn screen_payload(screen: &Screen3270) -> Value {
    screen_payload_with_debug(screen, None)
}

fn screen_payload_with_debug(screen: &Screen3270, client: Option<&Tn3270Client>) -> Value {
    let (cursor_row, cursor_col) = screen.addr_to_row_col(screen.cursor_addr);
    let mut payload = json!({
        "text": screen.text_lines(),
        "ansi": screen.ansi_lines(),
        "cursor_row": cursor_row,
        "cursor_col": cursor_col,
        "keyboard_locked": screen.keyboard_locked,
        "can_accept_input": screen.can_accept_input(),
        "size": [ROWS, COLS],
        "input_fields": screen.input_fields(),
    });
    if let Some(c) = client {
        let hex: String = c
            .last_aid_payload
            .iter()
            .map(|b| format!("{b:02X}"))
            .collect::<Vec<_>>()
            .join(" ");
        let mut debug = json!({
            "last_aid_hex": hex,
            "last_aid_len": c.last_aid_payload.len(),
            "cursor_addr": screen.cursor_addr,
            "modified_fields": screen.modified_field_ranges(),
        });
        if let Some(err) = &c.last_aid_error {
            debug["last_aid_error"] = json!(err);
        }
        if let Some(rec) = c.raw_records.last() {
            let rec_hex: String = rec
                .iter()
                .map(|b| format!("{b:02X}"))
                .collect::<Vec<_>>()
                .join(" ");
            debug["last_inbound_hex"] = json!(rec_hex);
            debug["last_inbound_len"] = json!(rec.len());
        }
        payload["debug"] = debug;
    }
    payload
}

#[derive(Debug, Clone)]
pub struct TerminalHandler;

impl TerminalHandler {
    pub fn new() -> Self {
        Self
    }

    pub fn status(&self) -> &'static str {
        "ready"
    }

    pub fn handle(&self, action: &str, body: Option<Value>) -> Result<Value, String> {
        match action {
            "status" => {
                let guard = session_lock().lock().map_err(|e| e.to_string())?;
                if let Some(session) = guard.as_ref() {
                    Ok(json!({
                        "connected": true,
                        "session_name": "A",
                        "host": session.config.host,
                        "port": session.config.tn3270_port,
                        "user": session.config.user,
                        "ftp_creds_set": session.ftp_ready,
                    }))
                } else {
                    let cfg = get_config();
                    Ok(json!({
                        "connected": false,
                        "session_name": "A",
                        "host": cfg.host,
                        "port": cfg.tn3270_port,
                        "user": cfg.user,
                        "ftp_creds_set": false,
                    }))
                }
            }
            "connect" => {
                #[derive(Deserialize)]
                struct ConnectReq {
                    host: String,
                    port: u16,
                    user: String,
                    password: Option<String>,
                }
                let req: ConnectReq = serde_json::from_value(body.ok_or("Invalid connection payload")?)
                    .map_err(|_| "Invalid connection payload".to_string())?;

                let mut cfg = get_config();
                cfg.host = req.host.clone();
                cfg.tn3270_port = req.port;
                cfg.user = req.user.clone();
                if let Some(ref pw) = req.password {
                    cfg.password = pw.clone();
                }
                update_from_connect(&req.host, req.port, &req.user, req.password.as_deref());

                let client = Tn3270Client::connect(&cfg.host, cfg.tn3270_port)?;
                let ftp_ready = MainframeFtp::connect(&cfg).is_ok();

                let mut guard = session_lock().lock().map_err(|e| e.to_string())?;
                *guard = Some(LiveSession {
                    config: cfg,
                    client,
                    ftp_ready,
                });
                Ok(json!({ "status": "connected" }))
            }
            "disconnect" => {
                let mut guard = session_lock().lock().map_err(|e| e.to_string())?;
                *guard = None;
                Ok(json!({ "status": "disconnected" }))
            }
            "screen" => {
                let mut guard = session_lock().lock().map_err(|e| e.to_string())?;
                let session = guard.as_mut().ok_or("Not connected to mainframe terminal")?;
                let _ = session.client.poll();
                let _ = session.client.drain_inbound(100);
                Ok(screen_payload(&session.client.screen))
            }
            "wait-for" => {
                #[derive(Deserialize)]
                struct WaitReq {
                    text: String,
                    timeout: Option<f64>,
                }
                let req: WaitReq = serde_json::from_value(body.unwrap_or(json!({})))
                    .unwrap_or(WaitReq { text: String::new(), timeout: Some(10.0) });
                let timeout_ms = (req.timeout.unwrap_or(10.0) * 1000.0) as u64;
                let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms);

                loop {
                    let guard = session_lock().lock().map_err(|e| e.to_string())?;
                    let session = guard.as_ref().ok_or("Not connected to mainframe terminal")?;
                    let lines = session.client.screen.text_lines().join("\n");
                    if req.text.is_empty() || lines.to_uppercase().contains(&req.text.to_uppercase()) {
                        return Ok(screen_payload(&session.client.screen));
                    }
                    drop(guard);
                    if std::time::Instant::now() >= deadline {
                        return Err("wait-for timeout".into());
                    }
                    std::thread::sleep(std::time::Duration::from_millis(200));
                }
            }
            "input" => {
                #[derive(Deserialize)]
                struct InputReq {
                    text: String,
                }
                let req: InputReq = serde_json::from_value(body.ok_or("Invalid input payload")?)
                    .map_err(|_| "Invalid input payload".to_string())?;
                let mut guard = session_lock().lock().map_err(|e| e.to_string())?;
                let session = guard.as_mut().ok_or("Not connected to mainframe terminal")?;
                if !session.client.screen.can_accept_input() {
                    session.client.screen.snap_cursor_to_input_if_needed();
                }
                session.client.handle_local_input(&req.text)?;
                Ok(screen_payload(&session.client.screen))
            }
            "cursor" => {
                #[derive(Deserialize)]
                struct CursorReq {
                    row: usize,
                    col: usize,
                }
                let req: CursorReq = serde_json::from_value(body.ok_or("Invalid cursor payload")?)
                    .map_err(|_| "Invalid cursor payload".to_string())?;
                let mut guard = session_lock().lock().map_err(|e| e.to_string())?;
                let session = guard.as_mut().ok_or("Not connected to mainframe terminal")?;
                let addr = session.client.screen.row_col_to_addr(req.row, req.col);
                session.client.screen.set_cursor_editable(addr);
                Ok(screen_payload(&session.client.screen))
            }
            "aid" | "send" => {
                #[derive(Deserialize)]
                struct AidReq {
                    text: String,
                }
                let req: AidReq = serde_json::from_value(body.ok_or("Invalid AID payload")?)
                    .map_err(|_| "Invalid AID payload".to_string())?;
                let mut guard = session_lock().lock().map_err(|e| e.to_string())?;
                let session = guard.as_mut().ok_or("Not connected to mainframe terminal")?;
                session.client.send_aid(&req.text)?;
                Ok(screen_payload_with_debug(&session.client.screen, Some(&session.client)))
            }
            "send-fields" => {
                #[derive(Deserialize)]
                struct FieldReq {
                    row: usize,
                    col: usize,
                    value: String,
                }
                #[derive(Deserialize)]
                struct SendFieldsReq {
                    fields: Vec<FieldReq>,
                    aid: Option<String>,
                }
                let req: SendFieldsReq = serde_json::from_value(body.ok_or("Invalid send-fields payload")?)
                    .map_err(|_| "Invalid send-fields payload".to_string())?;
                let fields: Vec<(usize, usize, String)> = req
                    .fields
                    .iter()
                    .map(|f| (f.row, f.col, f.value.clone()))
                    .collect();
                let aid = req.aid.unwrap_or_else(|| "[enter]".to_string());
                let mut guard = session_lock().lock().map_err(|e| e.to_string())?;
                let session = guard.as_mut().ok_or("Not connected to mainframe terminal")?;
                session.client.send_fields(&fields, &aid)?;
                Ok(screen_payload(&session.client.screen))
            }
            "ftp-connect" => {
                #[derive(Deserialize)]
                struct FtpReq {
                    user: String,
                    password: String,
                }
                let req: FtpReq = serde_json::from_value(body.ok_or("Invalid ftp-connect payload")?)
                    .map_err(|_| "Invalid ftp-connect payload".to_string())?;
                let mut cfg = get_config();
                cfg.user = req.user;
                cfg.password = req.password;
                crate::connection::set_config(cfg.clone());
                MainframeFtp::connect(&cfg)?;
                if let Ok(mut guard) = session_lock().lock() {
                    if let Some(session) = guard.as_mut() {
                        session.config = cfg;
                        session.ftp_ready = true;
                    }
                }
                Ok(json!({ "status": "ok" }))
            }
            "cics" | "cics/transaction" => Ok(json!({ "status": "ok", "message": "CICS routing not yet implemented" })),
            _ => Err(format!("Unknown terminal action: {action}")),
        }
    }
}

impl Default for TerminalHandler {
    fn default() -> Self {
        Self::new()
    }
}

/// Returns true when a live TN3270 session is active.
pub fn is_connected() -> bool {
    session_lock()
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|_| true))
        .unwrap_or(false)
}

/// Open FTP using the active session config (or defaults).
pub fn open_ftp() -> Result<MainframeFtp, String> {
    let cfg = session_lock()
        .lock()
        .map_err(|e| e.to_string())?
        .as_ref()
        .map(|s| s.config.clone())
        .unwrap_or_else(get_config);
    MainframeFtp::connect(&cfg)
}
