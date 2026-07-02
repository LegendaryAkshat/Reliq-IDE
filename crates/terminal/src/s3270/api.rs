//! Persistent s3270 session — wrapped around native in-process lib3270 FFI.
use super::screen::TerminalScreen;
use reliq_lib3270_ffi::{Lib3270Api, MainframeSession};
use std::sync::Arc;

/// Snapshot of the 3270 screen.
#[derive(Debug, Clone)]
pub struct ScreenSnapshot {
    pub lines: Vec<String>,
    pub cursor_row: usize,
    pub cursor_col: usize,
    pub keyboard_locked: bool,
}

impl ScreenSnapshot {
    pub fn to_terminal_screen(&self) -> TerminalScreen {
        TerminalScreen::from_ascii_lines(
            self.lines.clone(),
            self.cursor_row,
            self.cursor_col,
            self.keyboard_locked,
        )
    }

    pub fn joined_text(&self) -> String {
        self.lines.join("\n")
    }
}

/// One long-lived s3270 FFI session.
pub struct PersistentSession {
    session: MainframeSession,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub last_aid: String,
    pub last_command: String,
    pub last_status: String,
}

impl PersistentSession {
    /// Start native in-process lib3270 session.
    pub fn open() -> Result<Self, String> {
        let api = Lib3270Api::load().map_err(|e| e.to_string())?;
        let api_arc = Arc::new(api);
        let session = MainframeSession::new(api_arc).map_err(|e| e.to_string())?;
        Ok(Self {
            session,
            host: None,
            port: None,
            last_aid: String::new(),
            last_command: String::new(),
            last_status: String::new(),
        })
    }

    pub fn is_connected(&self) -> bool {
        self.host.is_some()
    }

    pub fn last_command(&self) -> &str {
        &self.last_command
    }

    /// Connect to host:port using FFI connect_url.
    pub fn connect(&mut self, host: &str, port: u16) -> Result<(), String> {
        self.last_command = format!("Connect({host}:{port})");

        // Force Winsock initialization
        let _ = std::net::TcpStream::connect(format!("{host}:{port}"));

        let url = format!("tn3270://{host}:{port}");
        self.session.set_url(&url)?;
        self.session.reconnect(0)?;

        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        let mut connected = false;
        while std::time::Instant::now() < deadline {
            self.session.main_iterate(false);
            if self.session.is_connected() {
                connected = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }

        if !connected {
            return Err(format!("Connection to {host}:{port} timed out."));
        }

        self.session.wait_for_ready(30);
        for _ in 0..10 {
            self.session.main_iterate(false);
            std::thread::sleep(std::time::Duration::from_millis(20));
        }

        self.host = Some(host.to_string());
        self.port = Some(port);
        Ok(())
    }

    pub fn wait_input_field(&mut self, timeout_sec: u32) -> Result<(), String> {
        self.last_command = format!("Wait({timeout_sec},InputField)");
        self.session.wait_for_ready(timeout_sec as i32);
        Ok(())
    }

    pub fn wait_output(&mut self, timeout_sec: u32) -> Result<(), String> {
        self.last_command = format!("Wait({timeout_sec},Output)");
        self.session.wait_for_ready(timeout_sec as i32);
        Ok(())
    }

    pub fn disconnect(&mut self) -> Result<(), String> {
        self.last_command = "Disconnect".to_string();
        self.session.disconnect();
        self.host = None;
        self.port = None;
        Ok(())
    }

    pub fn wait_unlock(&mut self, max_ms: u64) -> Result<(), String> {
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(max_ms);
        while std::time::Instant::now() < deadline {
            self.session.main_iterate(false);
            if self.session.is_unlocked() {
                return Ok(());
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        Err(format!("keyboard still locked after {max_ms}ms"))
    }

    pub fn snapshot(&mut self) -> Result<ScreenSnapshot, String> {
        self.session.main_iterate(false);
        let matrix = self.session.read_screen_matrix();
        let mut lines = Vec::new();
        let rows = 24;
        let cols = 80;

        for i in 0..rows {
            let start = i * cols;
            let end = (i + 1) * cols;
            if start < matrix.len() {
                let end = end.min(matrix.len());
                let mut line = matrix[start..end].to_string();
                if line.len() < cols {
                    line.push_str(&" ".repeat(cols - line.len()));
                }
                lines.push(line);
            } else {
                lines.push(" ".repeat(cols));
            }
        }

        let cursor_addr = self.session.get_cursor_address();
        let cursor_row = (cursor_addr as usize / cols) + 1;
        let cursor_col = (cursor_addr as usize % cols) + 1;
        let keyboard_locked = !self.session.is_unlocked();

        Ok(ScreenSnapshot {
            lines,
            cursor_row,
            cursor_col,
            keyboard_locked,
        })
    }

    pub fn move_cursor(&mut self, row_1: usize, col_1: usize) -> Result<(), String> {
        self.last_command = format!("MoveCursor({row_1},{col_1})");
        let r = row_1.saturating_sub(1) as i32;
        let c = col_1.saturating_sub(1) as i32;
        self.session.set_cursor_position(r, c);
        Ok(())
    }

    pub fn type_text(&mut self, text: &str) -> Result<(), String> {
        if text.is_empty() {
            return Ok(());
        }
        self.last_command = format!("String(\"{text}\")");

        let mut rest = text;
        if rest.starts_with("[eraseeof]") || rest.starts_with("[ERASEEOF]") {
            self.session.erase_eof();
            rest = &rest[10..];
        }

        if !rest.is_empty() {
            self.session.send_string(rest);
        }
        Ok(())
    }

    pub fn tab(&mut self) -> Result<(), String> {
        self.last_command = "Tab".to_string();
        self.session.next_field();
        Ok(())
    }

    pub fn back_tab(&mut self) -> Result<(), String> {
        self.last_command = "BackTab".to_string();
        self.session.previous_field();
        Ok(())
    }

    pub fn key(&mut self, name: &str) -> Result<(), String> {
        self.last_command = name.to_string();
        match name.to_lowercase().as_str() {
            "left" => self.session.cursor_left(),
            "right" => self.session.cursor_right(),
            "up" => self.session.cursor_up(),
            "down" => self.session.cursor_down(),
            "tab" => self.session.next_field(),
            "backtab" => self.session.previous_field(),
            "eraseeof" => self.session.erase_eof(),
            "reset" => self.session.kybd_reset(),
            "enter" => self.session.send_enter(),
            "clear" => self.session.clear(),
            _ => {}
        }
        Ok(())
    }

    pub fn send_aid(&mut self, token: &str) -> Result<ScreenSnapshot, String> {
        self.last_command = format!("Aid({token})");
        self.last_aid = token.to_string();
        let upper = token.to_uppercase();
        if upper.contains("[ENTER]") {
            self.session.send_enter();
        } else if upper.contains("[CLEAR]") {
            self.session.clear();
        } else if upper.contains("[PA1]") {
            self.session.send_pa_key(1);
        } else if upper.contains("[PA2]") {
            self.session.send_pa_key(2);
        } else if upper.contains("[PA3]") {
            self.session.send_pa_key(3);
        } else {
            let mut matched = false;
            for pf in 1..=24 {
                if upper.contains(&format!("[PF{}]", pf)) {
                    self.session.send_pf_key(pf);
                    matched = true;
                    break;
                }
            }
            if !matched {
                return Err(format!("unknown AID token: {token}"));
            }
        }

        self.session.wait_for_ready(30);
        let _ = self.wait_unlock(30_000);
        self.snapshot()
    }

    pub fn send_fields(
        &mut self,
        fields: &[(usize, usize, String)],
        aid_token: &str,
        cursor: Option<(usize, usize)>,
    ) -> Result<ScreenSnapshot, String> {
        for (row, col, value) in fields {
            self.move_cursor(*row, *col)?;
            self.type_text(&format!("[eraseeof]{value}"))?;
        }
        if let Some((row, col)) = cursor {
            self.move_cursor(row, col)?;
        }
        self.send_aid(aid_token)
    }
}

impl Drop for PersistentSession {
    fn drop(&mut self) {
        let _ = self.disconnect();
    }
}
