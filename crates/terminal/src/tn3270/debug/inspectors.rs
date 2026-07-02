use crate::tn3270::screen::{bit6, FieldAttr, Screen3270, BUFFER_SIZE, COLS};

use super::types::{color_name, DecodedField, CursorInfo, ScreenSnapshot};

/// Inspect all fields on the 3270 screen buffer.
pub struct FieldInspector;

impl FieldInspector {
    pub fn all_fields(screen: &Screen3270) -> Vec<DecodedField> {
        let mut fields = Vec::new();
        for fa_addr in 0..BUFFER_SIZE {
            let fa = screen.fa_plane[fa_addr];
            if fa == 0 {
                continue;
            }
            fields.push(Self::field_at(screen, fa_addr));
        }
        fields
    }

    pub fn field_at(screen: &Screen3270, fa_addr: usize) -> DecodedField {
        let fa = screen.fa_plane[fa_addr];
        let attr = FieldAttr::from_fa_byte(fa);
        let start = fa_addr + 1;
        let end = screen.field_data_end(fa_addr);
        let text: String = if start < BUFFER_SIZE {
            (start..end.min(BUFFER_SIZE))
                .map(|i| screen.chars[i])
                .collect()
        } else {
            String::new()
        };
        let highlight = if attr.intensified {
            "intensified"
        } else if attr.hidden {
            "hidden"
        } else {
            "normal"
        };
        let (start_row, start_col) = screen.addr_to_row_col(start.min(BUFFER_SIZE - 1));
        DecodedField {
            start_addr: start,
            end_addr: end,
            length: end.saturating_sub(start),
            protected: attr.protected,
            numeric: attr.numeric,
            hidden: attr.hidden,
            modified: attr.modified,
            color: color_name(attr.color),
            highlight: highlight.into(),
            text,
            start_row,
            start_col,
        }
    }

    pub fn field_at_addr(screen: &Screen3270, addr: usize) -> Option<DecodedField> {
        screen.governing_field(addr).map(|(fa_addr, _)| Self::field_at(screen, fa_addr))
    }
}

/// Full screen inspection for debug overlay.
pub struct ScreenInspector;

impl ScreenInspector {
    pub fn inspect(screen: &Screen3270) -> serde_json::Value {
        let (cursor_row, cursor_col) = screen.addr_to_row_col(screen.cursor_addr);
        serde_json::json!({
            "rows": 24,
            "columns": COLS,
            "cursor": {
                "addr": screen.cursor_addr,
                "row": cursor_row,
                "col": cursor_col,
            },
            "keyboard_locked": screen.keyboard_locked,
            "can_accept_input": screen.can_accept_input(),
            "fields": FieldInspector::all_fields(screen),
            "text": screen.text_lines(),
            "modified_ranges": screen.modified_field_ranges(),
            "input_fields": screen.input_fields(),
        })
    }

    pub fn snapshot(screen: &Screen3270, index: usize, timestamp: String) -> ScreenSnapshot {
        let (cursor_row, cursor_col) = screen.addr_to_row_col(screen.cursor_addr);
        let fa_hex: String = screen
            .fa_plane
            .iter()
            .filter(|&&b| b != 0)
            .map(|b| format!("{b:02X}"))
            .collect::<Vec<_>>()
            .join(" ");
        ScreenSnapshot {
            index,
            timestamp,
            cursor_addr: screen.cursor_addr,
            cursor_row,
            cursor_col,
            keyboard_locked: screen.keyboard_locked,
            text: screen.text_lines(),
            fields: FieldInspector::all_fields(screen),
            fa_plane_hex: fa_hex,
        }
    }
}

/// Cursor position and governing field context.
pub struct CursorInspector;

impl CursorInspector {
    pub fn inspect(screen: &Screen3270) -> CursorInfo {
        let addr = screen.cursor_addr;
        let (row, col) = screen.addr_to_row_col(addr);
        let on_fa = screen.is_on_field_attr(addr);
        let protected = screen.is_protected(addr);
        let editable = screen.can_accept_input();
        let current_char = if addr < BUFFER_SIZE {
            screen.chars[addr].to_string()
        } else {
            String::new()
        };

        let (field_start, field_end) = if let Some((fa_addr, _)) = screen.governing_field(addr) {
            (Some(fa_addr + 1), Some(screen.field_data_end(fa_addr)))
        } else {
            (None, None)
        };

        CursorInfo {
            row,
            col,
            addr,
            in_field: !on_fa && field_start.is_some(),
            field_start,
            field_end,
            protected,
            editable,
            current_char,
        }
    }

    pub fn cell_info(screen: &Screen3270, row: usize, col: usize) -> serde_json::Value {
        let addr = screen.row_col_to_addr(row, col);
        let fa_byte = if addr < BUFFER_SIZE { screen.fa_plane[addr] } else { 0 };
        let is_fa = fa_byte != 0;
        let field = FieldInspector::field_at_addr(screen, addr);
        let char_at = if addr < BUFFER_SIZE {
            screen.chars[addr].to_string()
        } else {
            String::new()
        };
        let mdt = if is_fa {
            fa_byte & 1 != 0
        } else {
            screen
                .governing_field(addr)
                .map(|(_, fa)| fa & 1 != 0)
                .unwrap_or(false)
        };

        serde_json::json!({
            "addr": addr,
            "row": row,
            "col": col,
            "char": char_at,
            "is_field_attribute": is_fa,
            "fa_byte": if is_fa { format!("0x{:02X}", bit6(fa_byte)) } else { String::new() },
            "protected": screen.is_protected(addr),
            "mdt": mdt,
            "field": field,
        })
    }
}
