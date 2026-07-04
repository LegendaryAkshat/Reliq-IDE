//! Phase 1 — JCL source normalization.

use regex::Regex;
use std::sync::LazyLock;

use crate::models::source::{NormalizedLine, SourceSpan};

static LINE_ENDINGS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\r\n|\r").unwrap());

fn column_of_first_nonspace(line: &str) -> usize {
    for (i, ch) in line.chars().enumerate() {
        if ch != ' ' && ch != '\t' {
            return i + 1;
        }
    }
    1
}

fn has_statement_operation(line: &str) -> bool {
    if !line.starts_with("//") || line.len() >= 3 && line.as_bytes().get(2) == Some(&b'*') {
        return false;
    }
    let rest = &line[2..];
    if rest.trim().is_empty() {
        return false;
    }
    let mut i = 0usize;
    while i < rest.len() && i < 14 {
        let ch = rest.as_bytes()[i] as char;
        if ch == ' ' || ch == '\t' {
            i += 1;
        } else {
            break;
        }
    }
    if i >= 14 || i >= rest.len() {
        return false;
    }
    let start = i;
    while i < rest.len() && i < 14 {
        let ch = rest.as_bytes()[i] as char;
        if ch == ' ' || ch == '\t' {
            break;
        }
        i += 1;
    }
    let name = rest[start..i].trim();
    if name.is_empty() {
        return false;
    }
    let remainder = rest[i..].trim();
    if remainder.is_empty() {
        return false;
    }
    let op = remainder
        .split_whitespace()
        .next()
        .unwrap_or("")
        .split(',')
        .next()
        .unwrap_or("")
        .to_uppercase();
    matches!(
        op.as_str(),
        "JOB"
            | "EXEC"
            | "DD"
            | "PROC"
            | "PEND"
            | "JCLLIB"
            | "SET"
            | "INCLUDE"
            | "IF"
            | "ELSE"
            | "ENDIF"
            | "OUTPUT"
            | "COMMAND"
            | "XMIT"
            | "JCL"
    )
}

fn is_continuation(line: &str, prev_line: &str) -> bool {
    if !line.starts_with("//") {
        return false;
    }
    if line.len() >= 3 && line.as_bytes()[2] == b'*' {
        return false;
    }
    if has_statement_operation(line) {
        return false;
    }
    let name_field = if line.len() >= 16 {
        &line[2..16]
    } else {
        &line[2..]
    };
    let padded = format!("{name_field:14}");
    if padded.trim().is_empty() {
        return true;
    }
    prev_line.trim_end().ends_with(',')
}

fn merge_continuation(base: &str, cont: &str) -> String {
    let operand = if cont.starts_with("//") {
        cont[2..].trim_start()
    } else {
        cont.trim()
    };
    let base = base.trim_end();
    if base.ends_with(',') {
        format!("{base}{operand}")
    } else if operand.is_empty() {
        base.to_string()
    } else {
        format!("{base},{operand}")
    }
}

fn is_instream_start(text: &str) -> bool {
    let upper = text.to_uppercase();
    upper.contains(" DD ")
        && (upper.contains(" DD *")
            || upper.trim_end().ends_with(" DD *")
            || upper.contains(" DD DATA"))
}

/// Normalize JCL source into logical lines with source traceability.
pub fn normalize_source(
    content: &str,
    source_file: &str,
    member_name: &str,
) -> Vec<NormalizedLine> {
    let text = LINE_ENDINGS.replace_all(content, "\n");
    let raw_lines: Vec<&str> = text.split('\n').collect();
    let mut result = Vec::new();
    let mut i = 0usize;

    while i < raw_lines.len() {
        let raw = raw_lines[i];
        let original_line_no = i + 1;

        if raw.trim().is_empty() {
            i += 1;
            continue;
        }

        if raw.len() >= 3 && raw.starts_with("//") && raw.as_bytes()[2] == b'*' {
            result.push(NormalizedLine {
                span: SourceSpan {
                    source_file: source_file.to_string(),
                    line: original_line_no,
                    column: 1,
                    original_text: raw.to_string(),
                    normalized_text: raw.to_string(),
                    member_name: member_name.to_string(),
                },
                kind: "comment".to_string(),
                text: raw.to_string(),
                continuation_lines: Vec::new(),
            });
            i += 1;
            continue;
        }

        if raw.trim() == "/*" {
            result.push(NormalizedLine {
                span: SourceSpan {
                    source_file: source_file.to_string(),
                    line: original_line_no,
                    column: 1,
                    original_text: raw.to_string(),
                    normalized_text: raw.to_string(),
                    member_name: member_name.to_string(),
                },
                kind: "instream_end".to_string(),
                text: raw.trim().to_string(),
                continuation_lines: Vec::new(),
            });
            i += 1;
            continue;
        }

        if !raw.starts_with("//") {
            result.push(NormalizedLine {
                span: SourceSpan {
                    source_file: source_file.to_string(),
                    line: original_line_no,
                    column: 1,
                    original_text: raw.to_string(),
                    normalized_text: raw.to_string(),
                    member_name: member_name.to_string(),
                },
                kind: "instream_data".to_string(),
                text: raw.to_string(),
                continuation_lines: Vec::new(),
            });
            i += 1;
            continue;
        }

        let mut merged = raw.to_string();
        let mut cont_lines = Vec::new();
        let mut j = i + 1;
        while j < raw_lines.len() && is_continuation(raw_lines[j], &merged) {
            cont_lines.push(j + 1);
            merged = merge_continuation(&merged, raw_lines[j]);
            j += 1;
        }

        let kind = if is_instream_start(&merged) {
            "instream_start"
        } else {
            "statement"
        };

        result.push(NormalizedLine {
            span: SourceSpan {
                source_file: source_file.to_string(),
                line: original_line_no,
                column: column_of_first_nonspace(raw),
                original_text: raw.to_string(),
                normalized_text: merged.clone(),
                member_name: member_name.to_string(),
            },
            kind: kind.to_string(),
            text: merged,
            continuation_lines: cont_lines,
        });
        i = j;
    }

    result
}
