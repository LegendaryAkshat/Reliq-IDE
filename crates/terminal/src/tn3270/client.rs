use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use libtelnet_rs::compatibility::CompatibilityTable;
use libtelnet_rs::events::TelnetEvents;
use libtelnet_rs::telnet::op_command::{EOR as IAC_EOR, IAC, SEND};
use libtelnet_rs::telnet::op_option::{BINARY, EOR, TTYPE};
use libtelnet_rs::Parser;

use super::debug::DebugSession;
use super::protocol::{apply_write, build_read_modified, parse_aid_key, strip_aid_tokens};
use super::screen::Screen3270;
use super::wsf;

/// Terminal type reported on TTYPE subnegotiation (3279 required for TK5 extended streams).
const TERMINAL_TYPE: &[u8] = b"IBM-3279-3-E";

/// Short socket read timeout for poll/drain loops (never block the HTTP thread for seconds).
const POLL_READ_TIMEOUT_MS: u64 = 50;
const CONNECT_BANNER_MS: u64 = 8000;
/// Brief drain after sending AID to pick up instant localhost responses without blocking.
const AID_QUICK_DRAIN_MS: u64 = 5000;

pub struct Tn3270Client {
    stream: TcpStream,
    parser: Parser,
    pub screen: Screen3270,
    pub raw_records: Vec<Vec<u8>>,
    pub last_aid_payload: Vec<u8>,
    pub last_aid_error: Option<String>,
    pub debug: DebugSession,
}

impl Tn3270Client {
    pub fn connect(host: &str, port: u16) -> Result<Self, String> {
        let addr = format!("{host}:{port}");
        let stream = TcpStream::connect(&addr).map_err(|e| format!("TN3270 connect failed ({addr}): {e}"))?;
        stream.set_read_timeout(Some(Duration::from_millis(POLL_READ_TIMEOUT_MS))).map_err(|e| e.to_string())?;
        stream.set_nodelay(true).ok();

        let mut compat = CompatibilityTable::new();
        for opt in [BINARY, EOR, TTYPE] {
            compat.support(opt);
        }

        let mut client = Self {
            stream,
            parser: Parser::with_support(compat),
            screen: Screen3270::new(),
            raw_records: Vec::new(),
            last_aid_payload: Vec::new(),
            last_aid_error: None,
            debug: DebugSession::new(host, port),
        };

        client
            .wait_for_screen(CONNECT_BANNER_MS)
            .map_err(|e| format!("TN3270 initial screen timeout: {e}"))?;
        let deadline = std::time::Instant::now() + Duration::from_millis(30_000);
        while std::time::Instant::now() < deadline {
            let _ = client.drain_inbound(500);
            if crate::logon::TsoLogon::has_logon_input_field(&client.screen) {
                break;
            }
            let text = client.screen.text_lines().join("\n");
            if crate::logon::TsoLogon::is_logon_panel(&text)
                || crate::logon::TsoLogon::is_tso_ready(&text)
            {
                break;
            }
        }
        client.screen.snap_cursor_to_input_if_needed();
        Ok(client)
    }

    pub fn handle_local_input(&mut self, text: &str) -> Result<(), String> {
        self.debug.on_key_press(text, &self.screen);
        let cursor_before = self.screen.cursor_addr;
        if text == "\x08" || text == "\u{7f}" || text.eq_ignore_ascii_case("[BACKSPACE]") {
            self.screen.backspace();
        } else if text == "\t" || text.eq_ignore_ascii_case("[TAB]") {
            self.screen.tab_next_field();
        } else if text.eq_ignore_ascii_case("[BACKTAB]") || text.contains("\x1b[Z") {
            self.screen.tab_prev_field();
        } else if text == "[LEFT]" || text.ends_with("\x1b[D") {
            self.screen.cursor_left();
        } else if text == "[RIGHT]" || text.ends_with("\x1b[C") {
            self.screen.cursor_right();
        } else if text == "[UP]" || text.ends_with("\x1b[A") {
            self.screen.cursor_up();
        } else if text == "[DOWN]" || text.ends_with("\x1b[B") {
            self.screen.cursor_down();
        } else if text.eq_ignore_ascii_case("[eraseeof]") {
            self.screen.erase_to_field_end();
        } else if let Some(rest) = text
            .strip_prefix("[eraseeof]")
            .or_else(|| text.strip_prefix("[ERASEEOF]"))
        {
            self.screen.erase_to_field_end();
            for ch in rest.chars() {
                if ch >= ' ' {
                    let addr = self.screen.cursor_addr;
                    self.screen.type_char(ch);
                    self.debug.on_buffer_edit(addr, ch, &self.screen);
                }
            }
        } else {
            for ch in text.chars() {
                if ch >= ' ' {
                    let addr = self.screen.cursor_addr;
                    self.screen.type_char(ch);
                    self.debug.on_buffer_edit(addr, ch, &self.screen);
                }
            }
        }
        if self.screen.cursor_addr != cursor_before {
            self.debug.on_cursor_move(cursor_before, self.screen.cursor_addr, "local_input");
        }
        Ok(())
    }

    /// Send AID to host and return immediately; caller polls for the updated screen.
    pub fn send_aid(&mut self, text: &str) -> Result<(), String> {
        let aid_byte = parse_aid_key(text).ok_or_else(|| format!("not an AID key: {text}"))?;
        let plain = strip_aid_tokens(text);
        if !plain.is_empty() {
            for ch in plain.chars() {
                if ch >= ' ' {
                    self.screen.type_char(ch);
                }
            }
        }
        if !self.screen.can_accept_input() {
            self.screen.snap_cursor_to_input_if_needed();
        }
        let validation = self.debug.validate_aid(&self.screen, aid_byte);
        if aid_byte == 0x7D && !validation.valid {
            let msgs: Vec<_> = validation.issues.iter().map(|i| i.message.clone()).collect();
            return Err(format!(
                "Read Modified validation failed: {}",
                msgs.join("; ")
            ));
        }
        if aid_byte == 0x7D && !self.screen.can_accept_input() {
            return Err("Cursor is not in an input field — click the Option ===> field or press Tab before Enter".into());
        }
        if aid_byte == 0x7D {
            self.screen.clear_stale_mdt_before_aid();
        }
        let payload = build_read_modified(&self.screen, aid_byte);
        self.last_aid_payload = payload.clone();
        self.last_aid_error = None;
        self.screen.lock_keyboard();
        self.debug.on_keyboard_lock(true);
        if let Err(e) = self.send_record(&payload) {
            self.last_aid_error = Some(e.clone());
            return Err(e);
        }
        let _ = self.drain_inbound(AID_QUICK_DRAIN_MS);
        Ok(())
    }

    pub fn send_keys(&mut self, text: &str) -> Result<(), String> {
        if parse_aid_key(text).is_some() {
            self.send_aid(text)
        } else {
            self.handle_local_input(text)
        }
    }

    pub fn send_fields(
        &mut self,
        fields: &[(usize, usize, String)],
        aid_text: &str,
        cursor: Option<(usize, usize)>,
    ) -> Result<(), String> {
        for (row, col, value) in fields {
            let addr = self.screen.row_col_to_addr(*row, *col);
            self.screen.set_cursor(addr);
            self.screen.erase_to_field_end();
            for ch in value.chars() {
                if ch >= ' ' {
                    self.screen.type_char(ch);
                }
            }
        }
        if let Some((row, col)) = cursor {
            self.screen
                .set_cursor_editable(self.screen.row_col_to_addr(row, col));
        }
        self.send_aid(aid_text)
    }

    /// Read any pending 3270 data (non-blocking, ≤50 ms).
    pub fn poll(&mut self) -> Result<bool, String> {
        self.read_inbound_once()
    }

    fn set_read_timeout_ms(&self, ms: u64) {
        self.stream.set_read_timeout(Some(Duration::from_millis(ms))).ok();
    }

    fn read_inbound_once(&mut self) -> Result<bool, String> {
        self.set_read_timeout_ms(POLL_READ_TIMEOUT_MS);
        let mut buf = [0u8; 4096];
        let updated = match self.stream.read(&mut buf) {
            Ok(0) => false,
            Ok(n) => {
                let events = self.parser.receive(&buf[..n]);
                self.process_events(events)?
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock || e.kind() == std::io::ErrorKind::TimedOut => {
                false
            }
            Err(e) => return Err(format!("TN3270 read failed: {e}")),
        };
        if updated {
            self.screen.unlock_keyboard();
            self.debug.on_keyboard_lock(false);
            self.debug.on_screen_update(&self.screen);
        }
        Ok(updated)
    }

    /// Drain inbound records until idle or `max_ms` elapsed.
    pub fn drain_inbound(&mut self, max_ms: u64) -> Result<bool, String> {
        let deadline = std::time::Instant::now() + Duration::from_millis(max_ms);
        let mut any = false;
        while std::time::Instant::now() < deadline {
            if self.read_inbound_once()? {
                any = true;
            } else {
                break;
            }
        }
        Ok(any)
    }

    pub fn send_record_raw(&mut self, payload: &[u8]) -> Result<(), String> {
        self.send_record(payload)
    }

    fn send_record(&mut self, payload: &[u8]) -> Result<(), String> {
        self.debug.on_packet_out(payload, &self.screen);
        let escaped = Parser::escape_iac(payload.to_vec());
        let mut out = escaped.to_vec();
        out.push(IAC);
        out.push(IAC_EOR);
        self.stream
            .write_all(&out)
            .map_err(|e| format!("TN3270 write failed: {e}"))?;
        self.stream.flush().ok();
        Ok(())
    }

    pub fn set_cursor_with_debug(&mut self, row: usize, col: usize) {
        let before = self.screen.cursor_addr;
        let addr = self.screen.row_col_to_addr(row, col);
        self.debug.on_mouse_click(row, col, &self.screen);
        self.screen.set_cursor_editable(addr);
        if self.screen.cursor_addr != before {
            self.debug.on_cursor_move(before, self.screen.cursor_addr, "mouse_click");
        }
    }

    fn write_event(&mut self, event: TelnetEvents) -> Result<(), String> {
        if let TelnetEvents::DataSend(bytes) = event {
            self.stream
                .write_all(&bytes)
                .map_err(|e| format!("TN3270 write failed: {e}"))?;
            self.stream.flush().ok();
        }
        Ok(())
    }

    fn process_events(&mut self, events: Vec<TelnetEvents>) -> Result<bool, String> {
        let mut screen_updated = false;
        for event in events {
            match event {
                TelnetEvents::DataSend(bytes) => {
                    self.stream
                        .write_all(&bytes)
                        .map_err(|e| format!("TN3270 write failed: {e}"))?;
                }
                TelnetEvents::DataReceive(bytes) => {
                    self.raw_records.push(bytes.to_vec());
                    self.debug.on_packet_in(&bytes, &self.screen);
                    if let Some(reply) = wsf::wsf_query_reply(&bytes) {
                        self.send_record(&reply)?;
                        let resend = self.last_aid_payload.clone();
                        if !resend.is_empty() {
                            std::thread::sleep(Duration::from_millis(50));
                            let _ = self.send_record(&resend);
                        }
                        for _ in 0..30 {
                            if self.read_inbound_once()? {
                                screen_updated = true;
                            }
                        }
                    } else {
                        apply_write(&mut self.screen, &bytes);
                        screen_updated = true;
                        self.debug.on_screen_update(&self.screen);
                    }
                }
                TelnetEvents::DecompressImmediate(bytes) => {
                    self.debug.on_packet_in(&bytes, &self.screen);
                    if let Some(reply) = wsf::wsf_query_reply(&bytes) {
                        self.send_record(&reply)?;
                        let resend = self.last_aid_payload.clone();
                        if !resend.is_empty() {
                            std::thread::sleep(Duration::from_millis(50));
                            let _ = self.send_record(&resend);
                        }
                        for _ in 0..30 {
                            if self.read_inbound_once()? {
                                screen_updated = true;
                            }
                        }
                    } else {
                        apply_write(&mut self.screen, &bytes);
                        screen_updated = true;
                        self.debug.on_screen_update(&self.screen);
                    }
                }
                TelnetEvents::Subnegotiation(sub) => {
                    if sub.option == TTYPE && sub.buffer.first() == Some(&SEND) {
                        if let Some(ev) = self
                            .parser
                            .subnegotiation(TTYPE, [0u8].iter().chain(TERMINAL_TYPE).cloned().collect::<Vec<_>>())
                        {
                            self.write_event(ev)?;
                        }
                    }
                }
                TelnetEvents::Negotiation(_) | TelnetEvents::IAC(_) => {}
            }
        }
        self.stream.flush().ok();
        Ok(screen_updated)
    }

    fn wait_for_screen(&mut self, timeout_ms: u64) -> Result<(), String> {
        let deadline = std::time::Instant::now() + Duration::from_millis(timeout_ms);
        while std::time::Instant::now() < deadline {
            if self.read_inbound_once()? {
                return Ok(());
            }
        }
        Err("no screen update received".into())
    }
}

impl Drop for Tn3270Client {
    fn drop(&mut self) {
        self.stream.shutdown(std::net::Shutdown::Both).ok();
    }
}
