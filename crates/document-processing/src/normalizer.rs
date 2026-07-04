use regex::Regex;
use std::sync::LazyLock;

static LF_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\r\n").unwrap());
static SPACE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[ \t]+$").unwrap());
static MULTI_LINE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\n{3,}").unwrap());

/// Clean and normalize raw document body text:
/// 1. Normalize line endings to Unix style (`\n`).
/// 2. Strip trailing whitespaces on each line.
/// 3. Collapse multiple consecutive empty lines to at most 2 newlines.
/// 4. Trim leading and trailing document whitespaces.
pub fn normalize(raw: &str) -> String {
    // 1. Normalize line endings
    let lf_normalized = LF_RE.replace_all(raw, "\n");

    // 2. Strip trailing whitespaces on each line
    let mut line_normalized = String::new();
    for line in lf_normalized.lines() {
        let stripped = SPACE_RE.replace(line, "");
        line_normalized.push_str(&stripped);
        line_normalized.push('\n');
    }

    // 3. Collapse multiple empty lines
    let collapsed = MULTI_LINE_RE.replace_all(&line_normalized, "\n\n");

    // 4. Trim document
    collapsed.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_line_endings() {
        let raw = "Hello\r\nWorld\r\n\r\nTest   \r\n\r\n\r\nDone";
        let cleaned = normalize(raw);
        assert_eq!(cleaned, "Hello\nWorld\n\nTest\n\nDone");
    }
}
