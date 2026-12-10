use std::sync::{Mutex, OnceLock};

use serde::Deserialize;

use serde_json::{Value, json};

use crate::connection::{MainframeConfig, get_config, update_from_connect};

use crate::ftp::MainframeFtp;

use crate::logon::TsoLogon;

use crate::s3270::{COLS, ROWS, S3270Client};

#[allow(dead_code)]
struct LiveSession {
    config: MainframeConfig,

    client: S3270Client,

    ftp_ready: bool,
}

static LIVE_SESSION: OnceLock<Mutex<Option<LiveSession>>> = OnceLock::new();

fn session_lock() -> &'static Mutex<Option<LiveSession>> {
    LIVE_SESSION.get_or_init(|| Mutex::new(None))
}

fn screen_payload(client: &S3270Client) -> Value {
    let mut payload = client.screen.to_json();

    if let Some(obj) = payload.as_object_mut() {
        obj.insert(
            "debug".to_string(),
            json!({

                "backend": "s3270",

                "persistent": true,

                "connected": client.is_connected(),

                "last_command": client.last_command(),

                "last_aid": client.last_aid_cmd,

            }),
        );
    }

    payload
}

#[derive(Debug, Clone)]

pub struct TerminalHandler;

impl TerminalHandler {
    pub fn new() -> Self {
        Self
    }

    #[allow(dead_code)]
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

                        "backend": "s3270",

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

                        "backend": "s3270",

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

                let req: ConnectReq =
                    serde_json::from_value(body.ok_or("Invalid connection payload")?)
                        .map_err(|_| "Invalid connection payload".to_string())?;

                let mut cfg = get_config();

                cfg.host = req.host.clone();

                cfg.tn3270_port = req.port;

                cfg.user = req.user.clone();

                if let Some(ref pw) = req.password {
                    cfg.password = pw.clone();
                }

                update_from_connect(&req.host, req.port, &req.user, req.password.as_deref());

                let client = S3270Client::connect(&cfg.host, cfg.tn3270_port)?;

                let ftp_ready = MainframeFtp::connect(&cfg).is_ok();

                let mut guard = session_lock().lock().map_err(|e| e.to_string())?;

                *guard = Some(LiveSession {
                    config: cfg,

                    client,

                    ftp_ready,
                });

                Ok(json!({ "status": "connected", "backend": "s3270" }))
            }

            "disconnect" => {
                let mut guard = session_lock().lock().map_err(|e| e.to_string())?;

                *guard = None;

                Ok(json!({ "status": "disconnected" }))
            }

            "logon" => {
                #[derive(Deserialize)]

                struct LogonReq {
                    user: Option<String>,

                    password: Option<String>,
                }

                let req: LogonReq =
                    serde_json::from_value(body.unwrap_or(json!({}))).unwrap_or(LogonReq {
                        user: None,
                        password: None,
                    });

                let cfg = get_config();

                let user = req.user.unwrap_or_else(|| cfg.user.clone());

                let password = req.password.unwrap_or_else(|| cfg.password.clone());

                let mut guard = session_lock().lock().map_err(|e| e.to_string())?;

                let session = guard
                    .as_mut()
                    .ok_or("Not connected to mainframe terminal")?;

                TsoLogon::run(&mut session.client, &user, &password)?;

                Ok(screen_payload(&session.client))
            }

            "screen" => {
                let mut guard = session_lock().lock().map_err(|e| e.to_string())?;

                let session = guard
                    .as_mut()
                    .ok_or("Not connected to mainframe terminal")?;

                session.client.refresh()?;

                Ok(screen_payload(&session.client))
            }

            "wait-for" => {
                #[derive(Deserialize)]

                struct WaitReq {
                    text: String,

                    timeout: Option<f64>,
                }

                let req: WaitReq =
                    serde_json::from_value(body.unwrap_or(json!({}))).unwrap_or(WaitReq {
                        text: String::new(),
                        timeout: Some(10.0),
                    });

                let timeout_ms = (req.timeout.unwrap_or(10.0) * 1000.0) as u64;

                let deadline =
                    std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms);

                loop {
                    let mut guard = session_lock().lock().map_err(|e| e.to_string())?;

                    let session = guard
                        .as_mut()
                        .ok_or("Not connected to mainframe terminal")?;

                    session.client.refresh()?;

                    let lines = session.client.screen.joined_text();

                    if req.text.is_empty()
                        || lines.to_uppercase().contains(&req.text.to_uppercase())
                    {
                        return Ok(screen_payload(&session.client));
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

                let session = guard
                    .as_mut()
                    .ok_or("Not connected to mainframe terminal")?;

                session.client.handle_local_input(&req.text)?;

                Ok(screen_payload(&session.client))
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

                let session = guard
                    .as_mut()
                    .ok_or("Not connected to mainframe terminal")?;

                session.client.set_cursor(req.row, req.col)?;

                Ok(screen_payload(&session.client))
            }

            "aid" | "send" => {
                #[derive(Deserialize)]

                struct AidReq {
                    text: String,
                }

                let req: AidReq = serde_json::from_value(body.ok_or("Invalid AID payload")?)
                    .map_err(|_| "Invalid AID payload".to_string())?;

                let mut guard = session_lock().lock().map_err(|e| e.to_string())?;

                let session = guard
                    .as_mut()
                    .ok_or("Not connected to mainframe terminal")?;

                session.client.send_aid(&req.text)?;

                Ok(screen_payload(&session.client))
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

                    cursor_row: Option<usize>,

                    cursor_col: Option<usize>,
                }

                let req: SendFieldsReq =
                    serde_json::from_value(body.ok_or("Invalid send-fields payload")?)
                        .map_err(|_| "Invalid send-fields payload".to_string())?;

                let fields: Vec<(usize, usize, String)> = req
                    .fields
                    .iter()
                    .map(|f| (f.row, f.col, f.value.clone()))
                    .collect();

                let aid = req.aid.unwrap_or_else(|| "[enter]".to_string());

                let cursor = match (req.cursor_row, req.cursor_col) {
                    (Some(row), Some(col)) => Some((row, col)),

                    _ => None,
                };

                let mut guard = session_lock().lock().map_err(|e| e.to_string())?;

                let session = guard
                    .as_mut()
                    .ok_or("Not connected to mainframe terminal")?;

                session.client.send_fields(&fields, &aid, cursor)?;

                Ok(screen_payload(&session.client))
            }

            "ftp-connect" => {
                #[derive(Deserialize)]

                struct FtpReq {
                    user: String,

                    password: String,
                }

                let req: FtpReq =
                    serde_json::from_value(body.ok_or("Invalid ftp-connect payload")?)
                        .map_err(|_| "Invalid ftp-connect payload".to_string())?;

                let mut cfg = get_config();

                cfg.user = req.user;

                cfg.password = req.password;

                crate::connection::set_config(cfg.clone());

                MainframeFtp::connect(&cfg)?;

                if let Ok(mut guard) = session_lock().lock()
                    && let Some(session) = guard.as_mut()
                {
                    session.config = cfg;

                    session.ftp_ready = true;
                }

                Ok(json!({ "status": "ok" }))
            }

            "cics" | "cics/transaction" => {
                Ok(json!({ "status": "ok", "message": "CICS routing not yet implemented" }))
            }

            action if action.starts_with("debug/") => {
                let sub = &action["debug/".len()..];

                Ok(json!({

                    "status": "ok",

                    "backend": "s3270",

                    "message": format!("debug/{sub} — native debug module disabled; use s3270 trace"),

                    "sub": sub,

                }))
            }

            "debug" => Ok(json!({

                "status": "ok",

                "backend": "s3270",

                "message": "debug overlay not available with s3270 backend",

            })),

            _ => Err(format!("Unknown terminal action: {action}")),
        }
    }
}

impl Default for TerminalHandler {
    fn default() -> Self {
        Self::new()
    }
}

pub fn is_connected() -> bool {
    session_lock()
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|_| true))
        .unwrap_or(false)
}

pub fn open_ftp() -> Result<MainframeFtp, String> {
    let cfg = session_lock()
        .lock()
        .map_err(|e| e.to_string())?
        .as_ref()
        .map(|s| s.config.clone())
        .unwrap_or_else(get_config);

    MainframeFtp::connect(&cfg)
}

// Silence unused import warnings for re-exported constants used in JSON.

const _: () = {
    let _ = COLS;

    let _ = ROWS;
};
