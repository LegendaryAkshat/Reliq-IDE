//! Regex search across indexed files.

use std::path::Path;

use regex::Regex;
use reliq_workspace::IndexResult;

use crate::config::max_regex_matches;

/// Max source files scanned per regex search (keeps low-end disks responsive).
fn regex_scan_limits() -> (usize, u64) {
    let h = reliq_config::hardware_limits();
    (h.max_regex_files, h.max_regex_file_bytes)
}

#[derive(Debug, Clone)]
pub struct RegexMatch {
    pub path: String,
    pub line: usize,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct RegexSearchResult {
    pub pattern: String,
    pub matches: Vec<RegexMatch>,
    pub files_scanned: usize,
    pub error: String,
}

impl RegexSearchResult {
    pub fn to_context(&self, limit: usize) -> String {
        if !self.error.is_empty() {
            return format!("Regex error: {}", self.error);
        }
        if self.matches.is_empty() {
            return format!("No regex matches for pattern `{}`.", self.pattern);
        }
        let mut lines = vec![format!(
            "Regex `{}` — {} match(es):",
            self.pattern,
            self.matches.len()
        )];
        for m in self.matches.iter().take(limit) {
            let snippet = m.text.trim();
            let clipped = if snippet.len() > 200 {
                &snippet[..200]
            } else {
                snippet
            };
            lines.push(format!("  {}:{}: {clipped}", m.path, m.line));
        }
        lines.join("\n")
    }
}

pub fn regex_search_index(
    index: &IndexResult,
    pattern: &str,
    max_matches: usize,
) -> RegexSearchResult {
    let rx = match Regex::new(&format!("(?i){pattern}")) {
        Ok(r) => r,
        Err(e) => {
            return RegexSearchResult {
                pattern: pattern.to_string(),
                matches: vec![],
                files_scanned: 0,
                error: e.to_string(),
            };
        }
    };

    let mut matches = Vec::new();
    let mut scanned = 0;
    let root = Path::new(&index.root);
    let (max_regex_files, max_regex_file_bytes) = regex_scan_limits();

    for entries in index.by_extension.values() {
        for entry in entries {
            if scanned >= max_regex_files {
                break;
            }
            let path = root.join(&entry.relative_path);
            if !path.is_file() {
                continue;
            }
            let meta = match std::fs::metadata(&path) {
                Ok(m) => m,
                Err(_) => continue,
            };
            if meta.len() > max_regex_file_bytes {
                continue;
            }
            let text = match std::fs::read_to_string(&path) {
                Ok(t) => t,
                Err(_) => continue,
            };
            if text.chars().take(4096).any(|c| c == '\0') {
                continue;
            }
            scanned += 1;
            for (i, line) in text.lines().enumerate() {
                if rx.is_match(line) {
                    matches.push(RegexMatch {
                        path: path.to_string_lossy().to_string(),
                        line: i + 1,
                        text: line.to_string(),
                    });
                    if matches.len() >= max_matches {
                        return RegexSearchResult {
                            pattern: pattern.to_string(),
                            matches,
                            files_scanned: scanned,
                            error: String::new(),
                        };
                    }
                }
            }
        }
    }

    RegexSearchResult {
        pattern: pattern.to_string(),
        matches,
        files_scanned: scanned,
        error: String::new(),
    }
}

pub fn suggest_regex_from_question(question: &str) -> Option<String> {
    let rx = Regex::new(r"[A-Z][A-Z0-9_-]{2,}").ok()?;
    let skip = [
        "WHAT", "WHICH", "WHERE", "WHEN", "HOW", "MANY", "THE", "ARE", "ALL", "COPYBOOK", "TABLE",
        "PROGRAM", "CHANGE", "CICS", "SCREEN", "ENTRY", "POINT", "CODEBASE", "TOTAL", "NUMBER",
        "LINES", "USED", "ENTIRE", "THERE", "HAVE",
    ];
    for cap in rx.find_iter(&question.to_uppercase()) {
        let tok = cap.as_str();
        if !skip.contains(&tok) && tok.len() >= 4 {
            return Some(tok.to_string());
        }
    }
    None
}

pub fn regex_search_for_question(index: &IndexResult, question: &str) -> RegexSearchResult {
    if let Some(token) = suggest_regex_from_question(question) {
        let escaped = regex::escape(&token);
        return regex_search_index(index, &escaped, max_regex_matches());
    }
    RegexSearchResult {
        pattern: String::new(),
        matches: vec![],
        files_scanned: 0,
        error: String::new(),
    }
}
