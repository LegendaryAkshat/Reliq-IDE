use super::driver::{sleep_ms, S3270Driver};
use super::screen::TerminalScreen;

pub struct S3270Client {
    driver: S3270Driver,
    pub screen: TerminalScreen,
    pub last_aid_cmd: String,
}

impl S3270Client {
    pub fn connect(host: &str, port: u16) -> Result<Self, String> {
        let mut driver = S3270Driver::spawn()?;
        driver.connect(host, port)?;
        let mut client = Self {
            screen: TerminalScreen::default(),
            driver,
            last_aid_cmd: String::new(),
        };
        client.refresh()?;
        Ok(client)
    }

    pub fn refresh(&mut self) -> Result<(), String> {
        let lines = self.driver.ascii_screen().unwrap_or_default();
        let (cursor_row, cursor_col) = self.driver.query_cursor().unwrap_or((1, 1));
        let locked = self.driver.query_keyboard_lock().unwrap_or(false);
        self.screen = TerminalScreen::from_ascii_lines(lines, cursor_row, cursor_col, locked);
        Ok(())
    }

    pub fn wait_unlock(&mut self, secs: u32) -> Result<(), String> {
        self.driver.wait_unlock(secs)?;
        self.refresh()?;
        Ok(())
    }

    pub fn set_cursor(&mut self, row: usize, col: usize) -> Result<(), String> {
        self.driver.move_cursor(row, col)?;
        self.refresh()?;
        Ok(())
    }

    pub fn handle_local_input(&mut self, text: &str) -> Result<(), String> {
        if text == "\x08" || text == "\u{7f}" || text.eq_ignore_ascii_case("[BACKSPACE]") {
            self.driver.key("Left")?;
            self.driver.string_at(" ")?;
        } else if text == "\t" || text.eq_ignore_ascii_case("[TAB]") {
            self.driver.tab()?;
        } else if text.eq_ignore_ascii_case("[BACKTAB]") {
            self.driver.back_tab()?;
        } else if text == "[LEFT]" {
            self.driver.key("Left")?;
        } else if text == "[RIGHT]" {
            self.driver.key("Right")?;
        } else if text == "[UP]" {
            self.driver.key("Up")?;
        } else if text == "[DOWN]" {
            self.driver.key("Down")?;
        } else if text.eq_ignore_ascii_case("[eraseeof]") {
            self.driver.string_at("[eraseeof]")?;
        } else if let Some(rest) = text
            .strip_prefix("[eraseeof]")
            .or_else(|| text.strip_prefix("[ERASEEOF]"))
        {
            self.driver.string_at(&format!("[eraseeof]{rest}"))?;
        } else {
            for ch in text.chars() {
                if ch >= ' ' {
                    self.driver.string_at(&ch.to_string())?;
                }
            }
        }
        self.refresh()?;
        Ok(())
    }

    pub fn send_aid(&mut self, text: &str) -> Result<(), String> {
        self.last_aid_cmd = text.to_string();
        self.driver.aid(text)?;
        let _ = self.driver.wait_unlock(120);
        self.refresh()?;
        Ok(())
    }

    pub fn send_fields(
        &mut self,
        fields: &[(usize, usize, String)],
        aid_text: &str,
        cursor: Option<(usize, usize)>,
    ) -> Result<(), String> {
        for (row, col, value) in fields {
            self.driver.move_cursor(*row, *col)?;
            self.driver
                .string_at(&format!("[eraseeof]{value}"))?;
        }
        if let Some((row, col)) = cursor {
            self.driver.move_cursor(row, col)?;
        }
        self.send_aid(aid_text)
    }

    /// Type into the logon/command field (row with `===>`).
    pub fn type_in_command_field(&mut self, value: &str) -> Result<(), String> {
        let (row, col) = find_command_field_start(&self.screen);
        self.driver.move_cursor(row, col)?;
        self.driver.string_at(&format!("[eraseeof]{value}"))?;
        self.refresh()?;
        Ok(())
    }

    pub fn last_command(&self) -> &str {
        &self.driver.last_command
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
    use crate::logon::TsoLogon;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(max_ms);
    let mut last_log = std::time::Instant::now();
    let mut enter_sent = false;
    while std::time::Instant::now() < deadline {
        client.refresh().ok();
        let text = client.screen.joined_text();
        if TsoLogon::screen_ready_text(&text) {
            return Ok(());
        }
        if !enter_sent && TsoLogon::is_boot_banner(&text) && !TsoLogon::is_logon_panel(&text) {
            enter_sent = true;
            eprintln!("[wait] TK5 banner — sending Enter via s3270");
            let _ = client.send_aid("[ENTER]");
            sleep_ms(1500);
            continue;
        }
        if last_log.elapsed() >= std::time::Duration::from_secs(5) {
            eprintln!(
                "[wait] waiting for logon panel — {}",
                TsoLogon::logon_row_snippet_text(&text)
            );
            last_log = std::time::Instant::now();
        }
        sleep_ms(500);
    }
    Err(format!(
        "Logon screen not ready after {}s at 127.0.0.1:3270.\nLast screen:\n{}",
        max_ms / 1000,
        client.screen.joined_text()
    ))
}
