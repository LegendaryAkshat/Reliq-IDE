use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Direction of a TN3270 packet or event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    Inbound,
    Outbound,
}

/// Chronological debug event kinds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DbgEventKind {
    KeyPress,
    MouseClick,
    CursorMove,
    BufferEdit,
    FieldChange,
    MdtChange,
    PacketSend,
    PacketReceive,
    HostWrite,
    HostEraseWrite,
    KeyboardLock,
    KeyboardUnlock,
    DecodedOrders,
    DecodedStructuredField,
    DecodedQueryRequest,
    DecodedQueryReply,
    ApiRequest,
    ApiResponse,
    ValidationWarning,
    ScreenSnapshot,
    ReplayStep,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DbgEvent {
    pub seq: u64,
    pub timestamp: String,
    pub kind: DbgEventKind,
    pub summary: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecodedOrder {
    pub name: String,
    pub offset: usize,
    pub address: Option<usize>,
    pub raw: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attributes: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecodedField {
    pub start_addr: usize,
    pub end_addr: usize,
    pub length: usize,
    pub protected: bool,
    pub numeric: bool,
    pub hidden: bool,
    pub modified: bool,
    pub color: String,
    pub highlight: String,
    pub text: String,
    pub start_row: usize,
    pub start_col: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecodedPacket {
    pub timestamp: String,
    pub direction: Direction,
    pub packet_type: String,
    pub hex_dump: String,
    pub length: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor_addr: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor_row: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor_col: Option<usize>,
    pub orders: Vec<DecodedOrder>,
    pub fields: Vec<DecodedField>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub structured_fields: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wcc: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScreenSnapshot {
    pub index: usize,
    pub timestamp: String,
    pub cursor_addr: usize,
    pub cursor_row: usize,
    pub cursor_col: usize,
    pub keyboard_locked: bool,
    pub text: Vec<String>,
    pub fields: Vec<DecodedField>,
    pub fa_plane_hex: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CursorInfo {
    pub row: usize,
    pub col: usize,
    pub addr: usize,
    pub in_field: bool,
    pub field_start: Option<usize>,
    pub field_end: Option<usize>,
    pub protected: bool,
    pub editable: bool,
    pub current_char: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationIssue {
    pub severity: String,
    pub code: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationReport {
    pub valid: bool,
    pub aid: String,
    pub cursor_addr: usize,
    pub read_modified_hex: String,
    pub issues: Vec<ValidationIssue>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScreenDiff {
    pub cursor_changed: bool,
    pub cursor_from: Option<usize>,
    pub cursor_to: Option<usize>,
    pub text_changes: Vec<TextChange>,
    pub field_changes: Vec<FieldChange>,
    pub mdt_changes: Vec<MdtChange>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextChange {
    pub addr: usize,
    pub row: usize,
    pub col: usize,
    pub from: String,
    pub to: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldChange {
    pub start_addr: usize,
    pub kind: String,
    pub from: Option<String>,
    pub to: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MdtChange {
    pub fa_addr: usize,
    pub from: bool,
    pub to: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReplayFrame {
    pub index: usize,
    pub timestamp: String,
    pub event: DbgEvent,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub packet: Option<DecodedPacket>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub screen: Option<ScreenSnapshot>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<CursorInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReplayFile {
    pub version: u32,
    pub metadata: ReplayMetadata,
    pub frames: Vec<ReplayFrame>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReplayMetadata {
    pub created_at: String,
    pub host: String,
    pub port: u16,
    pub terminal_type: String,
    pub emulator: String,
    pub frame_count: usize,
    /// Reserved for cross-emulator comparison (x3270, wc3270 trace import).
    #[serde(default)]
    pub reference_emulator: Option<String>,
    #[serde(default)]
    pub reference_format: Option<String>,
}

pub fn hex_dump(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn now_iso() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

pub fn aid_name(aid: u8) -> String {
    match aid {
        0x6B => "PA3".into(),
        0x6C => "PA1".into(),
        0x6D => "CLEAR".into(),
        0x6E => "PA2".into(),
        0x7D => "ENTER".into(),
        0x7A => "PF10".into(),
        0x7B => "PF11".into(),
        0x7C => "PF12".into(),
        0xF1..=0xF9 => format!("PF{}", aid - 0xF0),
        0xC1..=0xC9 => format!("PF{}", aid - 0xB8),
        0x4A => "PF22".into(),
        0x4B => "PF23".into(),
        0x4C => "PF24".into(),
        other => format!("AID_0x{other:02X}"),
    }
}

pub fn color_name(c: crate::tn3270::screen::Color3270) -> String {
    format!("{:?}", c)
}
