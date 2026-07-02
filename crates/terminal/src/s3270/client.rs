use std::thread::sleep;
use std::time::Duration;
use super::screen::TerminalScreen;
use super::api::PersistentSession;

/// TN3270 client: thin wrapper over a Rust-managed persistent s3270 script session.
pub struct S3270Client {
    session: PersistentSession,
    pub screen: TerminalScreen,
    pub last_aid_cmd: String,
}

impl S3270Client {
    /// Open persistent s3270 and connect to host:port.
    pub fn connect(host: &str, port: u16) -> Result<Self, String> {
        let mut session = PersistentSession::open()?;
        session.connect(host, port)?;
        let mut client = Self {
            screen: TerminalScreen::default(),
            session,
            last_aid_cmd: String::new(),
        };
        client.refresh()?;
        Ok(client)
    }

    pub fn refresh(&mut self) -> Result<(), String> {
        let snap = self.session.snapshot()?;
        self.screen = snap.to_terminal_screen();
        Ok(())
    }

    pub fn wait_unlock(&mut self) -> Result<(), String> {
        self.session.wait_unlock(30_000)?;
        self.refresh()?;
        Ok(())
    }

    pub fn set_cursor(&mut self, row: usize, col: usize) -> Result<(), String> {
        self.session.move_cursor(row, col)?;
        self.refresh()?;
        Ok(())
    }

    pub fn handle_local_input(&mut self, text: &str) -> Result<(), String> {
        if text == "\x08" || text == "\u{7f}" || text.eq_ignore_ascii_case("[BACKSPACE]") {
            self.session.key("Left")?;
            self.session.type_text(" ")?;
        } else if text == "\t" || text.eq_ignore_ascii_case("[TAB]") {
            self.session.tab()?;
        } else if text.eq_ignore_ascii_case("[BACKTAB]") {
            self.session.back_tab()?;
        } else if text == "[LEFT]" {
            self.session.key("Left")?;
        } else if text == "[RIGHT]" {
            self.session.key("Right")?;
        } else if text == "[UP]" {
            self.session.key("Up")?;
        } else if text == "[DOWN]" {
            self.session.key("Down")?;
        } else if text.eq_ignore_ascii_case("[eraseeof]") {
            self.session.type_text("[eraseeof]")?;
        } else if let Some(rest) = text
            .strip_prefix("[eraseeof]")
            .or_else(|| text.strip_prefix("[ERASEEOF]"))
        {
            self.session.type_text(&format!("[eraseeof]{rest}"))?;
        } else if !text.is_empty() {
            self.session.type_text(text)?;
        }
        self.refresh()?;
        Ok(())
    }

    pub fn send_aid(&mut self, text: &str) -> Result<(), String> {
        self.last_aid_cmd = text.to_string();
        let snap = self.session.send_aid(text)?;
        self.screen = snap.to_terminal_screen();
        Ok(())
    }

    pub fn send_fields(
        &mut self,
        fields: &[(usize, usize, String)],
        aid_text: &str,
        cursor: Option<(usize, usize)>,
    ) -> Result<(), String> {
        self.last_aid_cmd = aid_text.to_string();
        let snap = self.session.send_fields(fields, aid_text, cursor)?;
        self.screen = snap.to_terminal_screen();
        Ok(())
    }

    /// Type into the logon/command field (row with `===>`).
    pub fn type_in_command_field(&mut self, value: &str) -> Result<(), String> {
        let (row, col) = find_command_field_start(&self.screen);
        self.session.move_cursor(row, col)?;
        self.session.type_text(&format!("[eraseeof]{value}"))?;
        self.refresh()?;
        Ok(())
    }

    pub fn last_command(&self) -> &str {
        self.session.last_command()
    }

    pub fn is_connected(&self) -> bool {
        self.session.is_connected()
    }
}

fn find_command_field_start(screen: &TerminalScreen) -> (usize, usize) {
    for (i, line) in screen.lines.iter().enumerate() {
        let upper = line.to_uppercase();
        if let Some(pos) = upper.find("LOGON ===>") {
            return (i + 1, pos + "LOGON ===>".len() + 1);
        }
        if let Some(pos) = upper.find("OPTION ===>") {
            return (i + 1, pos + "OPTION ===>".len() + 1);
        }
        if let Some(pos) = line.find("===>") {
            return (i + 1, pos + 4);
        }
    }
    (23, 10)
}

pub fn wait_for_logon_screen(client: &mut S3270Client, max_ms: u64) -> Result<(), String> {
    use crate::live_poll::StallGuard;
    use crate::logon::TsoLogon;

    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(max_ms);
    let mut stall = StallGuard::new();
    let mut enter_sent = false;

    while std::time::Instant::now() < deadline {
        client.refresh().ok();
        let text = client.screen.joined_text();

        if TsoLogon::screen_ready_text(&text) {
            eprintln!("[s3270] logon screen ready");
            return Ok(());
        }

        if !enter_sent && TsoLogon::is_boot_banner(&text) && !TsoLogon::is_logon_panel(&text) {
            enter_sent = true;
            eprintln!("[s3270] TK5 banner — Enter");
            let _ = client.send_aid("[ENTER]");
            sleep(Duration::from_millis(800));
            stall.reset();
            continue;
        }

        let reason = format!(
            "logon panel | {}",
            TsoLogon::logon_row_snippet_text(&text)
        );
        if let Err(msg) = stall.check(&reason) {
            eprintln!("[s3270] last cmd: {}", client.last_command());
            eprintln!("[s3270] screen:\n{text}");
            return Err(msg);
        }

        sleep(Duration::from_millis(400));
    }

    client.refresh().ok();
    Err(format!(
        "Logon screen not ready after {}s.\nLast cmd: {}\nLast screen:\n{}",
        max_ms / 1000,
        client.last_command(),
        client.screen.joined_text()
    ))
}
