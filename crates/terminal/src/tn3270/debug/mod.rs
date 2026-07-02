mod history;
mod inspectors;
pub mod logger;
mod packet;
pub mod types;
mod validation;

#[cfg(test)]
mod tests;

use serde_json::{json, Value};

use history::ScreenHistory;
use inspectors::{CursorInspector, ScreenInspector};
use logger::{DebugLogger, ReplayEngine, ReplayRecorder, log_packet};
use packet::PacketDecoder;
use types::{DbgEventKind, Direction};
use validation::ValidationEngine;
use crate::tn3270::screen::Screen3270;

pub use types::{
    CursorInfo, DbgEvent, DecodedField, DecodedPacket, DecodedOrder, ReplayFile, ReplayFrame,
    ScreenDiff, ScreenSnapshot, ValidationReport,
};

/// Central debug session — all TN3270 diagnostic state lives here.
/// When `enabled` is false, hook methods return immediately (near-zero cost).
pub struct DebugSession {
    pub enabled: bool,
    pub logger: DebugLogger,
    pub history: ScreenHistory,
    pub recorder: ReplayRecorder,
    pub replay: ReplayEngine,
    last_packet_in: Option<types::DecodedPacket>,
    last_packet_out: Option<types::DecodedPacket>,
}

impl DebugSession {
    pub fn new(host: &str, port: u16) -> Self {
        let enabled = std::env::var("RELIQ_TN3270_DEBUG")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
        Self {
            enabled,
            logger: DebugLogger::new(),
            history: ScreenHistory::new(),
            recorder: ReplayRecorder::new(host, port),
            replay: ReplayEngine::new(),
            last_packet_in: None,
            last_packet_out: None,
        }
    }

    pub fn set_enabled(&mut self, on: bool) {
        self.enabled = on;
        if on {
            self.logger.log(
                DbgEventKind::Custom,
                "Debug mode enabled",
                None,
            );
        }
    }

    pub fn on_screen_update(&mut self, screen: &Screen3270) {
        if !self.enabled {
            return;
        }
        self.history.push(screen);
        self.logger.log(
            DbgEventKind::ScreenSnapshot,
            format!("Screen snapshot #{}", self.history.len()),
            None,
        );
    }

    pub fn on_packet_in(&mut self, bytes: &[u8], screen: &Screen3270) {
        if !self.enabled {
            return;
        }
        let decoded = log_packet(
            &mut self.logger,
            &mut self.recorder,
            Direction::Inbound,
            bytes,
            Some(screen),
        );
        if decoded.structured_fields.is_some() {
            self.logger.log(
                DbgEventKind::DecodedStructuredField,
                format!("WSF: {}", decoded.packet_type),
                serde_json::to_value(&decoded).ok(),
            );
        }
        if decoded.packet_type.contains("Query") {
            self.logger.log(
                DbgEventKind::DecodedQueryRequest,
                "Host Query Request",
                serde_json::to_value(&decoded).ok(),
            );
        }
        if !decoded.orders.is_empty() {
            self.logger.log(
                DbgEventKind::DecodedOrders,
                format!("{} orders decoded", decoded.orders.len()),
                Some(json!({ "orders": decoded.orders })),
            );
        }
        self.last_packet_in = Some(decoded);
    }

    pub fn on_packet_out(&mut self, bytes: &[u8], screen: &Screen3270) {
        if !self.enabled {
            return;
        }
        let decoded = log_packet(
            &mut self.logger,
            &mut self.recorder,
            Direction::Outbound,
            bytes,
            Some(screen),
        );
        if decoded.packet_type.contains("Query Reply") {
            self.logger.log(
                DbgEventKind::DecodedQueryReply,
                "Query Reply sent",
                serde_json::to_value(&decoded).ok(),
            );
        }
        self.last_packet_out = Some(decoded);
    }

    pub fn on_key_press(&mut self, key: &str, screen: &Screen3270) {
        if !self.enabled {
            return;
        }
        let cursor = CursorInspector::inspect(screen);
        self.logger.log(
            DbgEventKind::KeyPress,
            format!("Key: {key}"),
            Some(json!({ "key": key, "cursor": cursor })),
        );
    }

    pub fn on_mouse_click(&mut self, row: usize, col: usize, screen: &Screen3270) {
        if !self.enabled {
            return;
        }
        let cell = CursorInspector::cell_info(screen, row, col);
        self.logger.log(
            DbgEventKind::MouseClick,
            format!("Click ({row},{col})"),
            Some(cell),
        );
    }

    pub fn on_cursor_move(&mut self, from: usize, to: usize, reason: &str) {
        if !self.enabled {
            return;
        }
        self.logger.log(
            DbgEventKind::CursorMove,
            format!("Cursor {from} → {to} ({reason})"),
            Some(json!({ "from": from, "to": to, "reason": reason })),
        );
    }

    pub fn on_buffer_edit(&mut self, addr: usize, ch: char, screen: &Screen3270) {
        if !self.enabled {
            return;
        }
        self.logger.log(
            DbgEventKind::BufferEdit,
            format!("Typed '{ch}' at addr {addr}"),
            Some(CursorInspector::cell_info(
                screen,
                addr / 80 + 1,
                addr % 80 + 1,
            )),
        );
    }

    pub fn on_keyboard_lock(&mut self, locked: bool) {
        if !self.enabled {
            return;
        }
        self.logger.log(
            if locked {
                DbgEventKind::KeyboardLock
            } else {
                DbgEventKind::KeyboardUnlock
            },
            if locked {
                "Keyboard locked"
            } else {
                "Keyboard unlocked"
            },
            None,
        );
    }

    pub fn on_api_request(&mut self, action: &str, body: &Value, screen: &Screen3270) {
        if !self.enabled {
            return;
        }
        let cursor = CursorInspector::inspect(screen);
        self.logger.log(
            DbgEventKind::ApiRequest,
            format!("API {action}"),
            Some(json!({
                "action": action,
                "body": body,
                "cursor": cursor,
                "keyboard_locked": screen.keyboard_locked,
                "can_accept_input": screen.can_accept_input(),
            })),
        );
    }

    pub fn on_api_response(&mut self, action: &str, packet_sent: bool, detail: Value) {
        if !self.enabled {
            return;
        }
        self.logger.log(
            DbgEventKind::ApiResponse,
            format!("API {action} response"),
            Some(json!({
                "action": action,
                "packet_sent": packet_sent,
                "detail": detail,
            })),
        );
    }

    pub fn validate_aid(&mut self, screen: &Screen3270, aid: u8) -> types::ValidationReport {
        let report = ValidationEngine::validate_before_transmit(screen, aid);
        if self.enabled {
            for issue in &report.issues {
                self.logger.log(
                    DbgEventKind::ValidationWarning,
                    format!("[{}] {}", issue.code, issue.message),
                    Some(json!(issue)),
                );
            }
        }
        report
    }

    pub fn debug_payload(&self, screen: &Screen3270) -> Value {
        if !self.enabled {
            return json!({ "enabled": false });
        }
        json!({
            "enabled": true,
            "screen": ScreenInspector::inspect(screen),
            "cursor": CursorInspector::inspect(screen),
            "last_packet_in": self.last_packet_in,
            "last_packet_out": self.last_packet_out,
            "event_count": self.logger.events().len(),
            "history_count": self.history.len(),
            "recording": self.recorder.recording,
            "replay_position": self.replay.position,
        })
    }

    pub fn handle_command(&mut self, sub: &str, body: Option<Value>, screen: &Screen3270) -> Result<Value, String> {
        match sub {
            "enable" => {
                self.set_enabled(true);
                Ok(json!({ "enabled": true }))
            }
            "disable" => {
                self.set_enabled(false);
                Ok(json!({ "enabled": false }))
            }
            "status" => Ok(json!({
                "enabled": self.enabled,
                "event_count": self.logger.events().len(),
                "history_count": self.history.len(),
                "recording": self.recorder.recording,
                "replay_loaded": self.replay.file.is_some(),
                "replay_position": self.replay.position,
            })),
            "logs" => {
                let limit = body
                    .as_ref()
                    .and_then(|b| b.get("limit"))
                    .and_then(|v| v.as_u64())
                    .unwrap_or(100) as usize;
                let events: Vec<_> = self.logger.recent(limit).into_iter().cloned().collect();
                Ok(json!({ "events": events, "total": self.logger.events().len() }))
            }
            "screen" => Ok(ScreenInspector::inspect(screen)),
            "cursor" => Ok(serde_json::to_value(CursorInspector::inspect(screen)).unwrap()),
            "cell" => {
                let row = body.as_ref().and_then(|b| b.get("row")).and_then(|v| v.as_u64()).unwrap_or(1) as usize;
                let col = body.as_ref().and_then(|b| b.get("col")).and_then(|v| v.as_u64()).unwrap_or(1) as usize;
                Ok(CursorInspector::cell_info(screen, row, col))
            }
            "validate" => {
                let aid = body
                    .as_ref()
                    .and_then(|b| b.get("aid"))
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0x7D) as u8;
                let report = self.validate_aid(screen, aid);
                Ok(serde_json::to_value(report).unwrap())
            }
            "history" => {
                let snaps: Vec<_> = self.history.all().iter().map(|s| json!({
                    "index": s.index,
                    "timestamp": s.timestamp,
                    "cursor_addr": s.cursor_addr,
                    "keyboard_locked": s.keyboard_locked,
                })).collect();
                Ok(json!({ "screens": snaps, "count": self.history.len() }))
            }
            "latest" => {
                let snap = self.history.latest().cloned();
                Ok(json!({ "screen": snap }))
            }
            "diff" => {
                let from = body.as_ref().and_then(|b| b.get("from")).and_then(|v| v.as_u64()).map(|v| v as usize);
                let to = body.as_ref().and_then(|b| b.get("to")).and_then(|v| v.as_u64()).map(|v| v as usize);
                let diff = match (from, to) {
                    (Some(f), Some(t)) => self.history.diff(f, t),
                    _ => self.history.diff_previous(),
                };
                Ok(json!({ "diff": diff }))
            }
            "screen_at" => {
                let idx = body.as_ref().and_then(|b| b.get("index")).and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                let snap = self.history.at(idx).cloned();
                Ok(json!({ "screen": snap }))
            }
            "decode" => {
                let hex = body.as_ref().and_then(|b| b.get("hex")).and_then(|v| v.as_str()).unwrap_or("");
                let dir = body.as_ref().and_then(|b| b.get("direction")).and_then(|v| v.as_str()).unwrap_or("inbound");
                let bytes: Vec<u8> = hex
                    .split_whitespace()
                    .filter_map(|s| u8::from_str_radix(s, 16).ok())
                    .collect();
                let direction = if dir == "outbound" {
                    Direction::Outbound
                } else {
                    Direction::Inbound
                };
                let decoded = PacketDecoder::decode(&bytes, direction);
                Ok(serde_json::to_value(decoded).unwrap())
            }
            "replay/list" => {
                Ok(json!({ "files": self.recorder.list_saved(), "dir": self.recorder.replay_dir().display().to_string() }))
            }
            "replay/start" => {
                self.recorder.start();
                Ok(json!({ "recording": true }))
            }
            "replay/stop" => {
                self.recorder.stop();
                Ok(json!({ "recording": false, "frames": self.recorder.frames.len() }))
            }
            "replay/export" => {
                let name = body.as_ref().and_then(|b| b.get("name")).and_then(|v| v.as_str()).unwrap_or("session.tnr");
                let path = self.recorder.replay_dir().join(name);
                self.recorder.export(&path)?;
                Ok(json!({ "path": path.display().to_string(), "frames": self.recorder.frames.len() }))
            }
            "replay/import" => {
                let name = body.as_ref().and_then(|b| b.get("name")).and_then(|v| v.as_str()).ok_or("name required")?;
                let path = self.recorder.replay_dir().join(name);
                self.replay.load_path(&path)?;
                Ok(json!({ "loaded": true, "frames": self.replay.file.as_ref().map(|f| f.frames.len()) }))
            }
            "replay/step" | "replay/next" => {
                let frame = self.replay.next();
                Ok(json!({ "frame": frame, "position": self.replay.position }))
            }
            "replay/previous" => {
                let frame = self.replay.previous();
                Ok(json!({ "frame": frame, "position": self.replay.position }))
            }
            "replay/goto" => {
                let idx = body.as_ref().and_then(|b| b.get("index")).and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                let frame = self.replay.goto(idx);
                Ok(json!({ "frame": frame, "position": self.replay.position }))
            }
            "replay/pause" => {
                self.replay.pause();
                Ok(json!({ "paused": true }))
            }
            "replay/resume" => {
                self.replay.resume();
                Ok(json!({ "paused": false }))
            }
            "replay/viewer" => Ok(self.replay.viewer_state()),
            "replay/diff" => Ok(json!({ "diff": self.replay.diff_with_previous() })),
            "clear" => {
                self.logger.clear();
                Ok(json!({ "cleared": true }))
            }
            other => Err(format!("Unknown debug command: {other}")),
        }
    }
}
