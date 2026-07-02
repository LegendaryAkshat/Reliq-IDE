use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::inspectors::{CursorInspector, ScreenInspector};
use super::packet::PacketDecoder;
use super::types::{
    now_iso, DbgEvent, DbgEventKind, DecodedPacket, Direction, ReplayFile, ReplayFrame,
    ReplayMetadata,
};
use crate::tn3270::screen::Screen3270;

const MAX_LOG_EVENTS: usize = 10_000;
const REPLAY_VERSION: u32 = 1;

/// Chronological event logger for TN3270 debug mode.
pub struct DebugLogger {
    events: Vec<DbgEvent>,
    next_seq: u64,
}

impl DebugLogger {
    pub fn new() -> Self {
        Self {
            events: Vec::new(),
            next_seq: 1,
        }
    }

    pub fn log(&mut self, kind: DbgEventKind, summary: impl Into<String>, detail: Option<Value>) {
        let event = DbgEvent {
            seq: self.next_seq,
            timestamp: now_iso(),
            kind,
            summary: summary.into(),
            detail,
        };
        self.next_seq += 1;
        if self.events.len() >= MAX_LOG_EVENTS {
            self.events.remove(0);
        }
        self.events.push(event);
    }

    pub fn events(&self) -> &[DbgEvent] {
        &self.events
    }

    pub fn recent(&self, limit: usize) -> Vec<&DbgEvent> {
        let start = self.events.len().saturating_sub(limit);
        self.events[start..].iter().collect()
    }

    pub fn clear(&mut self) {
        self.events.clear();
        self.next_seq = 1;
    }
}

impl Default for DebugLogger {
    fn default() -> Self {
        Self::new()
    }
}

/// Records session timeline for offline replay.
pub struct ReplayRecorder {
    pub recording: bool,
    pub frames: Vec<ReplayFrame>,
    pub metadata: ReplayMetadata,
    replay_dir: PathBuf,
}

impl ReplayRecorder {
    pub fn new(host: &str, port: u16) -> Self {
        Self {
            recording: false,
            frames: Vec::new(),
            metadata: ReplayMetadata {
                created_at: now_iso(),
                host: host.into(),
                port,
                terminal_type: "IBM-3279-3-E".into(),
                emulator: "reliq-terminal".into(),
                frame_count: 0,
                reference_emulator: None,
                reference_format: None,
            },
            replay_dir: default_replay_dir(),
        }
    }

    pub fn start(&mut self) {
        self.recording = true;
        self.frames.clear();
        self.metadata.created_at = now_iso();
    }

    pub fn stop(&mut self) {
        self.recording = false;
        self.metadata.frame_count = self.frames.len();
    }

    pub fn record_frame(
        &mut self,
        event: DbgEvent,
        packet: Option<DecodedPacket>,
        screen: Option<&Screen3270>,
    ) {
        if !self.recording {
            return;
        }
        let cursor = screen.map(CursorInspector::inspect);
        let snap = screen.map(|s| ScreenInspector::snapshot(s, self.frames.len(), now_iso()));
        self.frames.push(ReplayFrame {
            index: self.frames.len(),
            timestamp: event.timestamp.clone(),
            event,
            packet,
            screen: snap,
            cursor,
        });
        self.metadata.frame_count = self.frames.len();
    }

    pub fn export(&self, path: &Path) -> Result<(), String> {
        let file = ReplayFile {
            version: REPLAY_VERSION,
            metadata: self.metadata.clone(),
            frames: self.frames.clone(),
        };
        let json = serde_json::to_string_pretty(&file).map_err(|e| e.to_string())?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        fs::write(path, json).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn import(path: &Path) -> Result<ReplayFile, String> {
        let data = fs::read_to_string(path).map_err(|e| e.to_string())?;
        serde_json::from_str(&data).map_err(|e| format!("Invalid replay file: {e}"))
    }

    pub fn list_saved(&self) -> Vec<String> {
        let mut files = Vec::new();
        if let Ok(entries) = fs::read_dir(&self.replay_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) == Some("tnr") {
                    if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                        files.push(name.to_string());
                    }
                }
            }
        }
        files.sort();
        files
    }

    pub fn replay_dir(&self) -> &Path {
        &self.replay_dir
    }
}

/// Step-through replay engine (no live mainframe required).
pub struct ReplayEngine {
    pub file: Option<ReplayFile>,
    pub position: usize,
    pub playing: bool,
    pub paused: bool,
}

impl ReplayEngine {
    pub fn new() -> Self {
        Self {
            file: None,
            position: 0,
            playing: false,
            paused: false,
        }
    }

    pub fn load(&mut self, file: ReplayFile) {
        self.position = 0;
        self.playing = false;
        self.paused = false;
        self.file = Some(file);
    }

    pub fn load_path(&mut self, path: &Path) -> Result<(), String> {
        let file = ReplayRecorder::import(path)?;
        self.load(file);
        Ok(())
    }

    pub fn start(&mut self) {
        self.playing = true;
        self.paused = false;
        self.position = 0;
    }

    pub fn stop(&mut self) {
        self.playing = false;
        self.paused = false;
        self.position = 0;
    }

    pub fn pause(&mut self) {
        self.paused = true;
    }

    pub fn resume(&mut self) {
        self.paused = false;
    }

    pub fn step(&mut self) -> Option<&ReplayFrame> {
        let file = self.file.as_ref()?;
        if self.position >= file.frames.len() {
            return None;
        }
        let frame = &file.frames[self.position];
        self.position += 1;
        Some(frame)
    }

    pub fn next(&mut self) -> Option<&ReplayFrame> {
        self.step()
    }

    pub fn previous(&mut self) -> Option<&ReplayFrame> {
        if self.position == 0 {
            return None;
        }
        self.position -= 1;
        self.file.as_ref().map(|f| &f.frames[self.position])
    }

    pub fn goto(&mut self, index: usize) -> Option<&ReplayFrame> {
        let file = self.file.as_ref()?;
        if index >= file.frames.len() {
            return None;
        }
        self.position = index;
        Some(&file.frames[index])
    }

    pub fn current(&self) -> Option<&ReplayFrame> {
        let file = self.file.as_ref()?;
        if self.position == 0 && !file.frames.is_empty() {
            return Some(&file.frames[0]);
        }
        if self.position > 0 && self.position <= file.frames.len() {
            return Some(&file.frames[self.position - 1]);
        }
        None
    }

    pub fn viewer_state(&self) -> Value {
        let frame = self.current();
        serde_json::json!({
            "position": self.position,
            "total": self.file.as_ref().map(|f| f.frames.len()).unwrap_or(0),
            "playing": self.playing,
            "paused": self.paused,
            "metadata": self.file.as_ref().map(|f| &f.metadata),
            "frame": frame,
        })
    }

    pub fn diff_with_previous(&self) -> Option<Value> {
        let file = self.file.as_ref()?;
        if self.position < 2 {
            return None;
        }
        let prev = &file.frames[self.position - 2];
        let curr = &file.frames[self.position - 1];
        let packet_diff = match (&prev.packet, &curr.packet) {
            (Some(a), Some(b)) => Some(super::packet::PacketAnalyzer::diff_packets(a, b)),
            _ => None,
        };
        Some(serde_json::json!({
            "event_from": &prev.event.kind,
            "event_to": &curr.event.kind,
            "cursor_from": prev.cursor,
            "cursor_to": curr.cursor,
            "packet_diff": packet_diff,
            "screen_changed": prev.screen.as_ref().map(|s| &s.text)
                != curr.screen.as_ref().map(|s| &s.text),
        }))
    }
}

impl Default for ReplayEngine {
    fn default() -> Self {
        Self::new()
    }
}

fn default_replay_dir() -> PathBuf {
    std::env::var("RELIQ_TN3270_REPLAY_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            std::env::temp_dir().join("reliq-tn3270-replays")
        })
}

/// Log an inbound or outbound packet with full decode.
pub fn log_packet(
    logger: &mut DebugLogger,
    recorder: &mut ReplayRecorder,
    direction: Direction,
    bytes: &[u8],
    screen: Option<&Screen3270>,
) -> DecodedPacket {
    let decoded = PacketDecoder::decode(bytes, direction);
    let kind = match direction {
        Direction::Inbound => {
            if decoded.packet_type.contains("Erase") {
                DbgEventKind::HostEraseWrite
            } else if decoded.packet_type.contains("Write") {
                DbgEventKind::HostWrite
            } else {
                DbgEventKind::PacketReceive
            }
        }
        Direction::Outbound => DbgEventKind::PacketSend,
    };
    let summary = format!(
        "{} {} ({} bytes, {})",
        match direction {
            Direction::Inbound => "←",
            Direction::Outbound => "→",
        },
        decoded.packet_type,
        decoded.length,
        decoded.aid.as_deref().unwrap_or("—"),
    );
    let detail = serde_json::to_value(&decoded).ok();
    let event = DbgEvent {
        seq: logger.next_seq,
        timestamp: now_iso(),
        kind: kind.clone(),
        summary: summary.clone(),
        detail: detail.clone(),
    };
    logger.log(kind, summary, detail);
    recorder.record_frame(event, Some(decoded.clone()), screen);
    decoded
}
