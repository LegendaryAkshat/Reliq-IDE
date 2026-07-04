use serde_json::{json, Value, Map};
use std::collections::HashSet;
use regex::Regex;
use std::sync::LazyLock;

static KEYWORD_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(atm|withdrawal|limit|deposit|transfer|mortgage|payroll|overdraft|balance|transaction|statement)\b").unwrap()
});

/// Parse key-value frontmatter block from a Markdown/text document.
/// Frontmatter starts with '---' at the beginning of the file and ends with '---'.
pub fn parse_frontmatter(content: &str) -> (Value, String) {
    if !content.starts_with("---") {
        return (Value::Null, content.to_string());
    }

    let mut lines = content.lines();
    // Skip the first "---"
    lines.next();

    let mut yaml_lines = Vec::new();
    let mut rest_lines = Vec::new();
    let mut in_frontmatter = true;

    for line in lines {
        if in_frontmatter {
            if line.trim() == "---" {
                in_frontmatter = false;
            } else {
                yaml_lines.push(line);
            }
        } else {
            rest_lines.push(line);
        }
    }

    if in_frontmatter {
        // We never saw the closing "---", so treat whole thing as content
        return (Value::Null, content.to_string());
    }

    let mut map = Map::new();
    for line in yaml_lines {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        if let Some(pos) = trimmed.find(':') {
            let key = trimmed[..pos].trim().to_string();
            let val_str = trimmed[pos + 1..].trim();

            let val = if val_str.eq_ignore_ascii_case("true") {
                json!(true)
            } else if val_str.eq_ignore_ascii_case("false") {
                json!(false)
            } else if let Ok(num) = val_str.parse::<i64>() {
                json!(num)
            } else if let Ok(num) = val_str.parse::<f64>() {
                json!(num)
            } else {
                // Strip optional quotes
                let cleaned_val = if (val_str.starts_with('"') && val_str.ends_with('"'))
                    || (val_str.starts_with('\'') && val_str.ends_with('\''))
                {
                    &val_str[1..val_str.len() - 1]
                } else {
                    val_str
                };
                json!(cleaned_val)
            };

            map.insert(key, val);
        }
    }

    let remaining_content = rest_lines.join("\n");
    (Value::Object(map), remaining_content)
}

/// Extract key business domain keywords from the document text
pub fn extract_keywords(content: &str) -> Vec<String> {
    let mut keywords = HashSet::new();
    for mat in KEYWORD_RE.find_iter(content) {
        keywords.insert(mat.as_str().to_lowercase());
    }
    let mut list: Vec<String> = keywords.into_iter().collect();
    list.sort();
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_frontmatter() {
        let raw = "---\ntitle: \"ATM Limit Increase\"\nactive: true\ncode: 42\n---\nActual content goes here.";
        let (meta, content) = parse_frontmatter(raw);
        assert_eq!(meta["title"], "ATM Limit Increase");
        assert_eq!(meta["active"], true);
        assert_eq!(meta["code"], 42);
        assert_eq!(content.trim(), "Actual content goes here.");
    }

    #[test]
    fn test_extract_keywords() {
        let text = "This program executes an ATM cash withdrawal and updates the balance.";
        let kw = extract_keywords(text);
        assert!(kw.contains(&"atm".to_string()));
        assert!(kw.contains(&"withdrawal".to_string()));
        assert!(kw.contains(&"balance".to_string()));
    }
}
