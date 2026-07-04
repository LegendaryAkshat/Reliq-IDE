use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use crate::models::{ProgramNode, VariableNode};
use crate::parser::parse_cobol_source;

#[derive(Debug, Clone)]
pub struct CopyDependency {
    pub name: String,
    pub line: usize,
    pub kind: String,
}

#[derive(Debug, Clone)]
pub struct CopyProcedureLink {
    pub from_para: String,
    pub copy_name: String,
    pub line: usize,
    pub link_kind: String,
}

#[derive(Debug, Default)]
pub struct CopyCatalog {
    paths: HashMap<String, String>,
}

impl CopyCatalog {
    pub fn resolve(&self, name: &str) -> Option<&str> {
        self.paths.get(&name.to_uppercase()).map(|s| s.as_str())
    }

    pub fn all_paths(&self) -> &HashMap<String, String> {
        &self.paths
    }

    pub fn load_file(&mut self, path: &Path) -> bool {
        let content = std::fs::read_to_string(path).unwrap_or_default();
        let (root, _) = parse_cobol_source(
            &content,
            &path
                .canonicalize()
                .unwrap_or_else(|_| path.to_path_buf())
                .to_string_lossy(),
            &path
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default(),
            Some(self),
            true,
        );
        if let crate::models::AstRoot::Copybook(cb) = root {
            let key = cb.name.to_uppercase();
            let resolved = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
            self.paths
                .insert(key, resolved.to_string_lossy().into_owned());
            true
        } else {
            false
        }
    }

    pub fn load_directory(&mut self, directory: &Path) -> usize {
        if !directory.is_dir() {
            return 0;
        }
        let mut count = 0;
        if let Ok(entries) = walkdir_collect(directory) {
            for fp in entries {
                let ext = fp
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_lowercase();
                if ext == "cpy"
                    && self.load_file(&fp) {
                        count += 1;
                    }
            }
        }
        count
    }
}

fn walkdir_collect(directory: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    let mut stack = vec![directory.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.is_file() {
                files.push(path);
            }
        }
    }
    files.sort();
    Ok(files)
}

/// COPY members and EXEC SQL INCLUDE names, optionally expanded from catalog.
pub fn collect_copybook_dependencies(
    program: &ProgramNode,
    catalog: Option<&CopyCatalog>,
    transitive: bool,
) -> Vec<CopyDependency> {
    let mut seen = HashSet::new();
    let mut items = Vec::new();

    fn add(
        name: &str,
        line: usize,
        kind: &str,
        seen: &mut HashSet<String>,
        items: &mut Vec<CopyDependency>,
        catalog: Option<&CopyCatalog>,
        transitive: bool,
    ) {
        let key = name.to_uppercase().trim().to_string();
        if key.is_empty() || !seen.insert(key.clone()) {
            return;
        }
        items.push(CopyDependency {
            name: key.clone(),
            line,
            kind: kind.to_string(),
        });
        if transitive
            && let Some(cat) = catalog
                && let Some(path) = cat.resolve(&key) {
                    let content = std::fs::read_to_string(path).unwrap_or_default();
                    let (root, _) = parse_cobol_source(
                        &content,
                        path,
                        &Path::new(path)
                            .file_stem()
                            .map(|s| s.to_string_lossy().into_owned())
                            .unwrap_or_default(),
                        Some(cat),
                        true,
                    );
                    if let crate::models::AstRoot::Copybook(cb) = root {
                        for nested in &cb.copies {
                            add(
                                &nested.name,
                                nested.span.line,
                                "copy",
                                seen,
                                items,
                                Some(cat),
                                transitive,
                            );
                        }
                    }
                }
    }

    for copy in &program.copies {
        add(
            &copy.name,
            copy.span.line,
            "copy",
            &mut seen,
            &mut items,
            catalog,
            transitive,
        );
    }

    fn scan_exec(
        blocks: &[crate::models::ExecBlock],
        seen: &mut HashSet<String>,
        items: &mut Vec<CopyDependency>,
        catalog: Option<&CopyCatalog>,
        transitive: bool,
    ) {
        for block in blocks {
            if block.kind == "SQL" {
                for inc in &block.includes {
                    add(
                        inc,
                        block.span.line,
                        "sql_include",
                        seen,
                        items,
                        catalog,
                        transitive,
                    );
                }
            }
        }
    }

    scan_exec(
        &program.exec_blocks,
        &mut seen,
        &mut items,
        catalog,
        transitive,
    );
    for para in &program.paragraphs {
        scan_exec(
            &para.exec_blocks,
            &mut seen,
            &mut items,
            catalog,
            transitive,
        );
    }

    items.sort_by(|a, b| a.line.cmp(&b.line).then_with(|| a.name.cmp(&b.name)));
    items
}

const LINK_RANK: &[(&str, i32)] = &[("include", 2), ("data_copy", 1)];

fn link_rank(kind: &str) -> i32 {
    LINK_RANK
        .iter()
        .find(|(k, _)| *k == kind)
        .map(|(_, r)| *r)
        .unwrap_or(0)
}

pub fn resolve_paragraph_for_line(
    program: &ProgramNode,
    line: usize,
    hidden_paras: &HashSet<String>,
) -> Option<String> {
    for para in &program.paragraphs {
        if hidden_paras.contains(&para.name) {
            continue;
        }
        let start = para.span.line;
        let end = if para.line_end > start {
            para.line_end
        } else {
            start + 999_999
        };
        if (start..=end).contains(&line) {
            return Some(para.name.clone());
        }
    }
    None
}

pub fn collect_copybook_procedure_links(
    program: &ProgramNode,
    hidden_paras: &HashSet<String>,
    entry_para: Option<&str>,
) -> Vec<CopyProcedureLink> {
    let mut best: HashMap<(String, String), CopyProcedureLink> = HashMap::new();

    let mut set_link =
        |from_para: Option<String>, copy_name: &str, line: usize, link_kind: &str| {
            let from_para = match from_para {
                Some(p) if !hidden_paras.contains(&p) => p,
                _ => return,
            };
            let key_name = copy_name.to_uppercase().trim().to_string();
            if key_name.is_empty() {
                return;
            }
            let key = (from_para.clone(), key_name.clone());
            let row = CopyProcedureLink {
                from_para,
                copy_name: key_name,
                line,
                link_kind: link_kind.to_string(),
            };
            if let Some(existing) = best.get(&key)
                && link_rank(link_kind) <= link_rank(&existing.link_kind) {
                    return;
                }
            best.insert(key, row);
        };

    for para in &program.paragraphs {
        if hidden_paras.contains(&para.name) {
            continue;
        }
        for block in &para.exec_blocks {
            if block.kind == "SQL" {
                for inc in &block.includes {
                    set_link(Some(para.name.clone()), inc, block.span.line, "include");
                }
            }
        }
    }

    for block in &program.exec_blocks {
        if block.kind == "SQL" {
            for inc in &block.includes {
                let para = resolve_paragraph_for_line(program, block.span.line, hidden_paras)
                    .or_else(|| entry_para.map(String::from));
                set_link(para, inc, block.span.line, "include");
            }
        }
    }

    for copy in &program.copies {
        let para = resolve_paragraph_for_line(program, copy.span.line, hidden_paras)
            .or_else(|| entry_para.map(String::from));
        set_link(para, &copy.name, copy.span.line, "data_copy");
    }

    let mut out: Vec<_> = best.into_values().collect();
    out.sort_by(|a, b| {
        a.line
            .cmp(&b.line)
            .then_with(|| a.copy_name.cmp(&b.copy_name))
    });
    out
}

/// Depth-first list of all variables (including group children and 88-levels).
pub fn flatten_variables(variables: &[VariableNode]) -> Vec<(String, String, String)> {
    let mut out = Vec::new();

    fn walk(nodes: &[VariableNode], out: &mut Vec<(String, String, String)>) {
        for var in nodes {
            let lvl = format!("{:02}", var.level);
            out.push((var.name.clone(), lvl, var.pic.clone().unwrap_or_default()));
            for cond in &var.conditions {
                out.push((cond.name.clone(), "88".to_string(), String::new()));
            }
            walk(&var.children, out);
        }
    }

    walk(variables, &mut out);
    out
}
