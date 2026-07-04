use regex::Regex;
use std::sync::LazyLock;

use crate::models::{NormalizedLine, SourceSpan};

static LINE_ENDINGS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\r\n|\r").unwrap());
static SEQ_PREFIX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d{6}\s+").unwrap());
static SEQ_SUFFIX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+\d{6,8}\s*$").unwrap());
static DIVISION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^\s*(\w[\w-]*)\s+DIVISION\s*\.?").unwrap());
#[allow(dead_code)]
static SECTION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^\s*(\w[\w-]*)\s+SECTION\s*\.?").unwrap());

fn split_areas(raw: &str) -> (char, String, String, String) {
    let line = raw.trim_end_matches(['\n', '\r']);
    if line.trim().is_empty() {
        return (' ', String::new(), String::new(), String::new());
    }

    if SEQ_PREFIX.is_match(line) {
        let code = SEQ_PREFIX.replacen(line, 1, "");
        let code = SEQ_SUFFIX.replace(&code, "");
        return (
            ' ',
            String::new(),
            String::new(),
            code.trim_end().to_string(),
        );
    }

    if line.len() < 7 {
        let stripped = line.trim().to_string();
        return (' ', String::new(), stripped.clone(), stripped);
    }

    let indicator = line.chars().nth(6).unwrap_or(' ');
    let code = if line.len() > 7 {
        line[7..line.len().min(72)].trim_end()
    } else {
        &line[7..]
    };

    if indicator == '*' || indicator == '/' {
        return (indicator, String::new(), code.to_string(), code.to_string());
    }

    let area_a = if code.len() >= 4 {
        code[..4].trim_end()
    } else {
        code.trim_end()
    };
    let area_b = if code.len() > 4 {
        code[4..].trim_end()
    } else {
        ""
    };
    (
        indicator,
        area_a.to_string(),
        area_b.to_string(),
        code.trim().to_string(),
    )
}

/// Normalize COBOL source into logical lines with source traceability.
pub fn normalize_source(
    content: &str,
    source_file: &str,
    member_name: &str,
) -> Vec<NormalizedLine> {
    let text = LINE_ENDINGS.replace_all(content, "\n");
    let raw_lines: Vec<&str> = text.split('\n').collect();
    let mut result = Vec::new();
    let mut i = 0;

    while i < raw_lines.len() {
        let raw = raw_lines[i];
        let original_line_no = i + 1;
        let mut cont_lines = Vec::new();

        if raw.trim().is_empty() {
            i += 1;
            continue;
        }

        let (indicator, area_a, area_b, code) = split_areas(raw);
        let mut merged_code = code.clone();
        let mut merged_raw = raw.to_string();

        while i + 1 < raw_lines.len() {
            let nxt = raw_lines[i + 1];
            let (nxt_ind, nxt_a, nxt_b, nxt_code) = split_areas(nxt);
            if (nxt_ind == '-'
                || (nxt_ind == ' ' || nxt_ind == 'D')
                    && nxt_a.is_empty()
                    && !nxt_b.is_empty()
                    && !DIVISION.is_match(&nxt_code))
                && nxt_ind == '-' {
                    i += 1;
                    cont_lines.push(i + 1);
                    let (_, _, cont_b, cont_full) = split_areas(nxt);
                    merged_code = format!(
                        "{} {}",
                        merged_code.trim_end(),
                        if cont_b.is_empty() {
                            &cont_full
                        } else {
                            &cont_b
                        }
                    );
                    merged_raw.push('\n');
                    merged_raw.push_str(nxt);
                    continue;
                }
            break;
        }

        if (indicator == '*' || indicator == '/') || (merged_code.is_empty() && area_a.is_empty()) {
            let kind = if indicator == '*' || indicator == '/' {
                "comment"
            } else {
                "blank"
            };
            if kind == "blank" {
                i += 1;
                continue;
            }
            let span = SourceSpan {
                source_file: source_file.to_string(),
                line: original_line_no,
                column: 8,
                original_text: merged_raw,
                normalized_text: merged_code.clone(),
                member_name: member_name.to_string(),
            };
            result.push(NormalizedLine {
                span,
                kind: kind.to_string(),
                text: merged_code,
                area_a,
                area_b,
                indicator: indicator.to_string(),
                continuation_lines: cont_lines,
            });
            i += 1;
            continue;
        }

        let span = SourceSpan {
            source_file: source_file.to_string(),
            line: original_line_no,
            column: 8,
            original_text: merged_raw,
            normalized_text: merged_code.clone(),
            member_name: member_name.to_string(),
        };
        result.push(NormalizedLine {
            span,
            kind: "code".to_string(),
            text: merged_code,
            area_a,
            area_b,
            indicator: indicator.to_string(),
            continuation_lines: cont_lines,
        });
        i += 1;
    }

    result
}
