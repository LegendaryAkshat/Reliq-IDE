//! Expand // INCLUDE MEMBER= statements by inlining member JCL.

use std::collections::HashSet;

use crate::include_catalog::IncludeCatalog;
use crate::models::source::{NormalizedLine, SourceSpan};
use crate::normalize::normalize_source;
use crate::parser::JCLParser;

fn is_include_statement(text: &str) -> bool {
    let mut parser = JCLParser::new();
    if let Some(stmt) = parser.parse_statement(text) {
        return stmt.operation.to_uppercase() == "INCLUDE" && stmt.name.is_none();
    }
    false
}

fn include_member_name(text: &str) -> Option<String> {
    let mut parser = JCLParser::new();
    let stmt = parser.parse_statement(text)?;
    if stmt.operation.to_uppercase() != "INCLUDE" {
        return None;
    }
    for p in &stmt.parameters {
        if p.name.as_deref().map(|n| n.to_uppercase()) == Some("MEMBER".into())
            && !p.value.is_empty()
        {
            return Some(p.value.clone());
        }
    }
    None
}

fn is_orphan_dd_continuation(text: &str) -> bool {
    let mut parser = JCLParser::new();
    if let Some(stmt) = parser.parse_statement(text) {
        return stmt.operation.to_uppercase() == "DD" && stmt.name.is_none();
    }
    false
}

pub fn expand_includes(
    lines: Vec<NormalizedLine>,
    catalog: &IncludeCatalog,
    max_depth: usize,
    depth: usize,
    seen: &HashSet<String>,
) -> Vec<NormalizedLine> {
    if depth >= max_depth || catalog.is_empty() {
        return lines;
    }

    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let ln = &lines[i];
        if ln.kind != "statement" || !is_include_statement(&ln.text) {
            out.push(ln.clone());
            i += 1;
            continue;
        }

        let Some(member) = include_member_name(&ln.text) else {
            out.push(ln.clone());
            i += 1;
            continue;
        };

        let member_key = member.to_uppercase();
        if seen.contains(&member_key) {
            out.push(ln.clone());
            i += 1;
            continue;
        }

        let Some(content) = catalog.get(&member) else {
            out.push(ln.clone());
            i += 1;
            continue;
        };

        let mut j = i + 1;
        while j < lines.len()
            && lines[j].kind == "statement"
            && is_orphan_dd_continuation(&lines[j].text)
        {
            j += 1;
        }

        let source_file = {
            let s = catalog.get_source(&member);
            if s.is_empty() {
                ln.span.source_file.clone()
            } else {
                s
            }
        };

        let member_lines = normalize_source(content, &source_file, &member);
        let mut next_seen = seen.clone();
        next_seen.insert(member_key);
        let expanded = expand_includes(member_lines, catalog, max_depth, depth + 1, &next_seen);

        for ml in expanded {
            let span = SourceSpan {
                source_file: if ml.span.source_file.is_empty() {
                    source_file.clone()
                } else {
                    ml.span.source_file.clone()
                },
                line: ml.span.line,
                column: ml.span.column,
                original_text: ml.span.original_text.clone(),
                normalized_text: ml.span.normalized_text.clone(),
                member_name: member.clone(),
            };
            out.push(NormalizedLine {
                span,
                kind: ml.kind,
                text: ml.text,
                continuation_lines: ml.continuation_lines.clone(),
            });
        }
        i = j;
    }
    out
}
