use super::packet::PacketDecoder;
use super::types::{
    hex_dump, ValidationIssue, ValidationReport, Direction,
};
use crate::tn3270::protocol::{build_read_modified, read_modified_cursor};
use crate::tn3270::screen::Screen3270;

/// Pre-transmission validation for Read Modified packets.
pub struct ValidationEngine;

impl ValidationEngine {
    pub fn validate_before_transmit(screen: &Screen3270, aid: u8) -> ValidationReport {
        let mut issues = Vec::new();
        let aid_name = super::types::aid_name(aid);
        let rm_cursor = read_modified_cursor(screen);
        let payload = build_read_modified(screen, aid);
        let rm_hex = hex_dump(&payload);
        let decoded = PacketDecoder::decode(&payload, Direction::Outbound);

        if aid == 0x7D {
            if !screen.can_accept_input() {
                issues.push(ValidationIssue {
                    severity: "error".into(),
                    code: "CURSOR_NOT_IN_INPUT".into(),
                    message: format!(
                        "Cursor at addr {} (row {}, col {}) is not in a writable field",
                        screen.cursor_addr,
                        screen.cursor_addr / 80 + 1,
                        screen.cursor_addr % 80 + 1,
                    ),
                });
            }

            if screen.is_on_field_attr(screen.cursor_addr) {
                issues.push(ValidationIssue {
                    severity: "error".into(),
                    code: "CURSOR_ON_FA".into(),
                    message: "Cursor is positioned on a field attribute byte".into(),
                });
            }

            if screen.cursor_addr >= 1920 {
                issues.push(ValidationIssue {
                    severity: "error".into(),
                    code: "CURSOR_OUT_OF_RANGE".into(),
                    message: format!("Cursor address {} exceeds buffer size", screen.cursor_addr),
                });
            }
        }

        for (start, end) in screen.modified_field_ranges() {
            if screen.is_protected(start) {
                issues.push(ValidationIssue {
                    severity: "error".into(),
                    code: "PROTECTED_FIELD_MODIFIED".into(),
                    message: format!("MDT set on protected field at addr {start}..{end}"),
                });
            }
            if start >= end {
                issues.push(ValidationIssue {
                    severity: "warning".into(),
                    code: "INVALID_FIELD_RANGE".into(),
                    message: format!("Invalid field range {start}..{end}"),
                });
            }
        }

        if rm_cursor >= 1920 {
            issues.push(ValidationIssue {
                severity: "error".into(),
                code: "RM_CURSOR_INVALID".into(),
                message: format!("Read Modified cursor address {rm_cursor} is out of range"),
            });
        }

        if payload.len() < 3 && aid == 0x7D {
            issues.push(ValidationIssue {
                severity: "warning".into(),
                code: "RM_TOO_SHORT".into(),
                message: "Read Modified packet is shorter than expected for Enter".into(),
            });
        }

        for field in &decoded.fields {
            if field.length > 256 {
                issues.push(ValidationIssue {
                    severity: "warning".into(),
                    code: "FIELD_TOO_LONG".into(),
                    message: format!(
                        "Field at addr {} has length {} — may indicate phantom MDT",
                        field.start_addr,
                        field.length
                    ),
                });
            }
        }

        if decoded.fields.is_empty() && aid == 0x7D && payload.len() <= 3 {
            issues.push(ValidationIssue {
                severity: "warning".into(),
                code: "NO_MDT_FIELDS".into(),
                message: "Enter with no modified fields and no SBA anchor — host may reject input".into(),
            });
        }

        let valid = !issues.iter().any(|i| i.severity == "error");

        ValidationReport {
            valid,
            aid: aid_name,
            cursor_addr: rm_cursor,
            read_modified_hex: rm_hex,
            issues,
        }
    }
}
