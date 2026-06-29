use serde_json::Value;

/// Extract outline symbols from COBOL or JCL source (mirrors `ide_routes.file_outline`).
pub fn get_outline_symbols(content: &str, ext: &str) -> Vec<Value> {
    let mut symbols = Vec::new();
    let ext = ext.to_lowercase();
    if ext == "jcl" || ext == "prc" || ext == "proc" {
        for (i, line) in content.lines().enumerate() {
            let line_num = i + 1;
            if line.trim().starts_with("//") {
                let trimmed = line.trim_start_matches('/').trim();
                if trimmed.contains(" EXEC ") {
                    let parts: Vec<&str> = trimmed.split_whitespace().collect();
                    if !parts.is_empty() {
                        symbols.push(serde_json::json!({
                            "kind": "step",
                            "name": parts[0],
                            "line": line_num
                        }));
                    }
                }
            }
        }
    } else if matches!(ext.as_str(), "cbl" | "cob" | "cobol" | "cpy" | "sqb") {
        for (i, line) in content.lines().enumerate() {
            let line_num = i + 1;
            if line.len() > 6 {
                let col7 = line.chars().nth(6).unwrap_or(' ');
                if col7 == '*' || col7 == '/' {
                    continue;
                }
                let rest = &line[6..];
                let trimmed = rest.trim();
                let upper = trimmed.to_uppercase();
                if upper.contains(" DIVISION") {
                    symbols.push(serde_json::json!({
                        "kind": "division",
                        "name": trimmed,
                        "line": line_num
                    }));
                } else if upper.contains(" SECTION") && !upper.contains("EXIT") {
                    symbols.push(serde_json::json!({
                        "kind": "section",
                        "name": trimmed,
                        "line": line_num
                    }));
                } else if trimmed.ends_with('.') && trimmed.len() > 1 {
                    let first_char = trimmed.chars().next().unwrap_or(' ');
                    if first_char.is_alphanumeric() {
                        let word = trimmed.trim_end_matches('.').trim();
                        let word_upper = word.to_uppercase();
                        if !word.contains(' ')
                            && !word_upper.starts_with("PROCEDURE")
                            && !word_upper.starts_with("DATA")
                        {
                            symbols.push(serde_json::json!({
                                "kind": "paragraph",
                                "name": word,
                                "line": line_num
                            }));
                        }
                    }
                }
            }
        }
    }
    symbols
}
