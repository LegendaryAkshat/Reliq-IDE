use std::sync::{OnceLock, RwLock};

use serde::Deserialize;
use serde_json::{json, Value};

struct TerminalSession {
    connected: bool,
    host: String,
    port: u16,
    user: String,
    screen_lines: Vec<String>,
    cursor_row: usize,
    cursor_col: usize,
}

static TERMINAL_SESSION: OnceLock<RwLock<TerminalSession>> = OnceLock::new();

fn get_session() -> &'static RwLock<TerminalSession> {
    TERMINAL_SESSION.get_or_init(|| {
        RwLock::new(TerminalSession {
            connected: false,
            host: String::new(),
            port: 23,
            user: String::new(),
            screen_lines: vec!["                                                                                ".to_string(); 24],
            cursor_row: 1,
            cursor_col: 1,
        })
    })
}

fn logon_screen(user: &str) -> Vec<String> {
    let mut lines = vec![
        "--------------------------------------------------------------------------------".to_string(),
        " TSO/E LOGON PANEL                                                             ".to_string(),
        "                                                                                ".to_string(),
        format!(" Enter userid ===> {:<8}                                                     ", user),
        "                                                                                ".to_string(),
        " Password     ===> ••••••••                                                     ".to_string(),
        " New Password ===>                                                              ".to_string(),
        "                                                                                ".to_string(),
        " Procedure    ===> IKJACCNT                                                     ".to_string(),
        " Acct Num     ===> ACCT#                                                        ".to_string(),
        " Size         ===> 4096                                                         ".to_string(),
        " Perform      ===>                                                              ".to_string(),
        " Command      ===>                                                              ".to_string(),
        "                                                                                ".to_string(),
        " Enter / to verify logon parameters.                                            ".to_string(),
        " Press Enter to logon or PF3 to exit.                                           ".to_string(),
        "--------------------------------------------------------------------------------".to_string(),
    ];
    while lines.len() < 24 {
        lines.push("                                                                                ".to_string());
    }
    lines
}

fn ready_screen() -> Vec<String> {
    let mut lines = vec![
        " READY                                                                          ".to_string(),
        "                                                                                ".to_string(),
    ];
    while lines.len() < 24 {
        lines.push("                                                                                ".to_string());
    }
    lines
}

fn ispf_screen() -> Vec<String> {
    let mut lines = vec![
        "------------------------- ISPF Primary Option Menu -----------------------------".to_string(),
        " Option ===>                                                                    ".to_string(),
        "                                                                                ".to_string(),
        " 0  Settings        Terminal and user parameters                                ".to_string(),
        " 1  View            Display source data or listings                             ".to_string(),
        " 2  Edit            Create or change source data                                ".to_string(),
        " 3  Utilities       Perform utility functions                                   ".to_string(),
        " 4  Foreground      Interactive language processing                             ".to_string(),
        " 5  Batch           Submit job for language processing                          ".to_string(),
        " 6  Command         Enter TSO or Workstation commands                           ".to_string(),
        " 7  Dialog Test     Perform dialog testing                                      ".to_string(),
        " 10 SCLM            Software Configuration and Library Manager                  ".to_string(),
        " 11 Workplace       ISPF Object/Action Workplace                                ".to_string(),
        "--------------------------------------------------------------------------------".to_string(),
    ];
    while lines.len() < 24 {
        lines.push("                                                                                ".to_string());
    }
    lines
}

fn screen_payload(session: &TerminalSession) -> Value {
    json!({
        "text": session.screen_lines,
        "cursor_row": session.cursor_row,
        "cursor_col": session.cursor_col,
        "size": [24, 80],
        "input_fields": if session.screen_lines.get(1).map(|l| l.contains("TSO/E LOGON PANEL")).unwrap_or(false) {
            json!([{"label": "userid", "value": session.user, "row": 3, "col": 18, "length": 8}])
        } else {
            json!([])
        }
    })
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
                let session = get_session().read().map_err(|e| e.to_string())?;
                Ok(json!({
                    "connected": session.connected,
                    "session_name": "A",
                    "host": session.host,
                    "port": session.port,
                    "user": session.user,
                    "ftp_creds_set": session.connected
                }))
            }
            "connect" => {
                #[derive(Deserialize)]
                struct ConnectReq { host: String, port: u16, user: String }
                let req: ConnectReq = serde_json::from_value(body.ok_or("Invalid connection payload")?)
                    .map_err(|_| "Invalid connection payload".to_string())?;
                let mut session = get_session().write().map_err(|e| e.to_string())?;
                session.connected = true;
                session.host = req.host;
                session.port = req.port;
                session.user = req.user.clone();
                session.screen_lines = logon_screen(&session.user);
                Ok(json!({ "status": "connected" }))
            }
            "disconnect" => {
                let mut session = get_session().write().map_err(|e| e.to_string())?;
                session.connected = false;
                session.host.clear();
                session.user.clear();
                session.screen_lines = vec!["                                                                                ".to_string(); 24];
                Ok(json!({ "status": "disconnected" }))
            }
            "screen" | "wait-for" => {
                let session = get_session().read().map_err(|e| e.to_string())?;
                Ok(screen_payload(&session))
            }
            "send" => {
                if let Some(b) = body {
                    #[derive(Deserialize)]
                    struct SendReq { text: String }
                    if let Ok(req) = serde_json::from_value::<SendReq>(b) {
                        let mut session = get_session().write().map_err(|e| e.to_string())?;
                        let upper = req.text.to_uppercase();
                        if upper.contains("[ENTER]") {
                            if session.screen_lines[1].contains("TSO/E LOGON PANEL") {
                                session.screen_lines = ready_screen();
                            } else if session.screen_lines[0].contains("READY") {
                                session.screen_lines = ispf_screen();
                            }
                        } else if upper.contains("ISPF") && session.screen_lines[0].contains("READY") {
                            session.screen_lines = ispf_screen();
                        } else if upper.contains("[PF3]") {
                            if session.screen_lines[0].contains("ISPF Primary Option Menu") {
                                session.screen_lines = ready_screen();
                            } else if session.screen_lines[0].contains("READY") {
                                session.screen_lines = logon_screen(&session.user);
                            }
                        }
                    }
                }
                Ok(json!({ "status": "ok" }))
            }
            "send-fields" | "ftp-connect" | "cics" => Ok(json!({ "status": "ok" })),
            _ => Err(format!("Unknown terminal action: {action}")),
        }
    }
}

impl Default for TerminalHandler {
    fn default() -> Self {
        Self::new()
    }
}
