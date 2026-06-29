//! Build RAG context from files open in the Browse viewer — mirrors `ui/browse_context.py`.

use std::collections::HashMap;
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;
use reliq_workspace::{
    dependencies_of, dependents_of, entity_id, EstateSnapshot, IndexResult,
};

static DEICTIC_PHRASES: &[&str] = &[
    "this program",
    "this file",
    "currently open",
    "open file",
    "open program",
    "the program",
    "being used",
    "this module",
    "active file",
    "selected file",
    "shown in the viewer",
    "in the viewer",
];

static SQL_TABLE_PATTERNS: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    [
        r"\bFROM\s+([A-Z][A-Z0-9_]{0,17})\b",
        r"\bJOIN\s+([A-Z][A-Z0-9_]{0,17})\b",
        r"\bUPDATE\s+([A-Z][A-Z0-9_]{0,17})\b",
        r"\bINTO\s+([A-Z][A-Z0-9_]{0,17})\b",
        r"\bTABLE\s+([A-Z][A-Z0-9_]{0,17})\b",
    ]
    .iter()
    .filter_map(|p| Regex::new(&format!("(?i){p}")).ok())
    .collect()
});

static COPY_PATTERN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?im)^\s*COPY\s+([A-Z0-9_-]+)").unwrap());

pub fn program_stem(filename: &str) -> String {
    Path::new(filename)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(filename)
        .to_uppercase()
}

pub fn question_refers_to_open_file(question: &str) -> bool {
    let ql = question.to_lowercase();
    DEICTIC_PHRASES.iter().any(|p| ql.contains(p))
}

fn tables_in_source(text: &str) -> Vec<String> {
    let skip = ["DUAL", "SET", "THE", "A", "AN", "TO", "OF"];
    let mut found = std::collections::HashSet::new();
    for pat in SQL_TABLE_PATTERNS.iter() {
        for cap in pat.captures_iter(text) {
            let name = cap[1].to_uppercase();
            if !skip.contains(&name.as_str()) {
                found.insert(name);
            }
        }
    }
    let mut v: Vec<_> = found.into_iter().collect();
    v.sort();
    v
}

fn copybooks_in_source(text: &str) -> Vec<String> {
    let mut found = std::collections::HashSet::new();
    for cap in COPY_PATTERN.captures_iter(text) {
        found.insert(cap[1].to_uppercase());
    }
    let mut v: Vec<_> = found.into_iter().collect();
    v.sort();
    v
}

fn find_entry<'a>(index: &'a IndexResult, focus: &HashMap<String, String>) -> Option<&'a reliq_workspace::FileEntry> {
    let ext = focus.get("ext").map(|s| s.as_str()).unwrap_or("");
    let path = focus.get("path").map(|s| s.as_str()).unwrap_or("");
    index
        .by_extension
        .get(ext)
        .and_then(|entries| entries.iter().find(|e| e.relative_path == path))
}

fn read_file_text(path: &Path, max_bytes: usize) -> Option<(String, bool)> {
    let data = std::fs::read(path).ok()?;
    let truncated = data.len() > max_bytes;
    let slice = if truncated { &data[..max_bytes] } else { &data };
    let text = String::from_utf8_lossy(slice).to_string();
    Some((text, truncated))
}

fn resolve_entity_id(store: &EstateSnapshot, program_name: &str, ext: &str) -> Option<String> {
    let stem = program_name.to_uppercase();
    let kind_order: &[&str] = if ext == "cpy" {
        &["copybook", "program"]
    } else if matches!(ext, "jcl" | "prc" | "proc") {
        &["jcl_job", "jcl_proc", "program"]
    } else {
        &["program", "copybook", "jcl_job", "jcl_proc"]
    };
    for kind in kind_order {
        let eid = entity_id(kind, &stem);
        if store.entities.contains_key(&eid) {
            return Some(eid);
        }
    }
    store
        .entities
        .values()
        .find(|e| e.name.to_uppercase() == stem)
        .map(|e| e.id.clone())
}

pub fn build_focus_context(
    store: &EstateSnapshot,
    root: &Path,
    index: &IndexResult,
    focus: &HashMap<String, String>,
) -> String {
    let name = focus.get("name").map(|s| s.as_str()).unwrap_or("");
    let path = focus.get("path").map(|s| s.as_str()).unwrap_or("");
    let program = focus
        .get("program_name")
        .cloned()
        .unwrap_or_else(|| program_stem(name));

    let mut lines = vec![
        "## Currently open in Browse viewer".to_string(),
        format!("- File: `{name}`"),
        format!("- Relative path: `{path}`"),
        format!("- Program / member name: **{program}**"),
    ];

    let mut source_text = String::new();
    if let Some(entry) = find_entry(index, focus) {
        let full = root.join(path);
        let full = if full.is_file() {
            full
        } else {
            Path::new(&entry.relative_path)
                .canonicalize()
                .unwrap_or_else(|_| root.join(&entry.relative_path))
        };
        if full.is_file() {
            if let Some((text, truncated)) = read_file_text(&full, 2_000_000) {
                if !text.chars().take(4096).any(|c| c == '\0') {
                    source_text = text.clone();
                    if truncated {
                        lines.push("- Note: source truncated to first 2 MB for display.".into());
                    }
                    lines.push("### Source excerpt (open file)".into());
                    let snippet: String = text.chars().take(6000).collect();
                    lines.push(format!("```\n{snippet}\n```"));
                }
            }
        }
    }

    if !source_text.is_empty() {
        let tables = tables_in_source(&source_text);
        if !tables.is_empty() {
            lines.push("### Tables / segments detected in source".into());
            for t in tables.iter().take(25) {
                lines.push(format!("- `{t}`"));
            }
        }
        let copies = copybooks_in_source(&source_text);
        if !copies.is_empty() {
            lines.push("### Copybooks detected in source (COPY statements)".into());
            for c in copies.iter().take(25) {
                lines.push(format!("- `{c}`"));
            }
        }
    }

    let ext = focus.get("ext").map(|s| s.as_str()).unwrap_or("");
    if let Some(eid) = resolve_entity_id(store, &program, ext) {
        if let Some(ent) = store.entities.get(&eid) {
            lines.push(format!("### Knowledge graph entity: [{}] {}", ent.kind, ent.name));
            let deps = dependencies_of(store, &eid);
            if !deps.is_empty() {
                lines.push("#### Outbound dependencies (what this member uses)".into());
                let mut tables = Vec::new();
                let mut copybooks = Vec::new();
                let mut other = Vec::new();
                for edge in deps.iter().take(40) {
                    let tgt = store.entities.get(&edge.to_id);
                    let label = tgt
                        .map(|t| format!("{} ({})", t.name, t.kind))
                        .unwrap_or_else(|| edge.to_id.clone());
                    let mut line = format!("- {} -> {}", edge.rel_type, label);
                    if !edge.source_file.is_empty() {
                        line.push_str(&format!(" @ {}:{}", edge.source_file, edge.line.unwrap_or(0)));
                    }
                    if tgt.map(|t| t.kind.as_str()) == Some("table") {
                        tables.push(line);
                    } else if tgt.map(|t| t.kind.as_str()) == Some("copybook") {
                        copybooks.push(line);
                    } else {
                        other.push(line);
                    }
                }
                if !tables.is_empty() {
                    lines.push("**Tables / DB2:**".into());
                    lines.extend(tables.into_iter().take(20));
                }
                if !copybooks.is_empty() {
                    lines.push("**Copybooks:**".into());
                    lines.extend(copybooks.into_iter().take(20));
                }
                if !other.is_empty() {
                    lines.extend(other.into_iter().take(15));
                }
            }
            let inbound = dependents_of(store, &eid);
            if !inbound.is_empty() {
                lines.push("#### Inbound references (what uses this member)".into());
                for edge in inbound.iter().take(12) {
                    let src = store.entities.get(&edge.from_id);
                    let label = src
                        .map(|s| format!("{} ({})", s.name, s.kind))
                        .unwrap_or_else(|| edge.from_id.clone());
                    lines.push(format!("- {label} -[{}]-> {}", edge.rel_type, ent.name));
                }
            }
        }
    }

    lines.join("\n")
}

pub fn focus_search_terms(focus: Option<&HashMap<String, String>>) -> String {
    let Some(focus) = focus else {
        return String::new();
    };
    format!(
        "{} {} {}",
        focus.get("program_name").cloned().unwrap_or_default(),
        focus.get("name").cloned().unwrap_or_default(),
        focus.get("path").cloned().unwrap_or_default()
    )
}

pub fn enrich_question_for_focus(question: &str, focus: Option<&HashMap<String, String>>) -> String {
    let Some(focus) = focus else {
        return question.to_string();
    };
    if !question_refers_to_open_file(question) {
        return question.to_string();
    }
    let program = focus
        .get("program_name")
        .cloned()
        .unwrap_or_else(|| program_stem(focus.get("name").map(|s| s.as_str()).unwrap_or("")));
    format!(
        "{} (Refer to program/member: {program}, file: {})",
        question.trim(),
        focus.get("name").cloned().unwrap_or_default()
    )
}
