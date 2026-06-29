//! PROC library catalog for cross-member PROC resolution.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::models::ast::ProcNode;
use crate::parser::ast_builder::{parse_jcl_source, AstRoot};

pub struct ProcCatalog {
    procs: HashMap<String, Vec<ProcNode>>,
    sources: HashMap<String, String>,
}

impl Default for ProcCatalog {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcCatalog {
    pub fn new() -> Self {
        Self {
            procs: HashMap::new(),
            sources: HashMap::new(),
        }
    }

    pub fn register(&mut self, proc: ProcNode, source_file: &str, alias: Option<&str>) {
        let key = proc.name.to_uppercase();
        self.procs.entry(key.clone()).or_default().push(proc);
        if !source_file.is_empty() {
            self.sources.insert(key.clone(), source_file.to_string());
        }
        if let Some(alias) = alias {
            let alias_key = alias.to_uppercase();
            if alias_key != key {
                if let Some(entries) = self.procs.get(&key).cloned() {
                    self.procs.insert(alias_key.clone(), entries);
                }
                if !source_file.is_empty() {
                    self.sources.insert(alias_key, source_file.to_string());
                }
            }
        }
    }

    pub fn get(&self, name: &str) -> Option<&ProcNode> {
        self.procs.get(&name.to_uppercase())?.first()
    }

    pub fn load_file(&mut self, path: &Path) -> Option<ProcNode> {
        let content = std::fs::read_to_string(path).ok()?;
        let resolved = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        let source_file = resolved.to_string_lossy().to_string();
        let member_name = path
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        let (root, _) = parse_jcl_source(&content, &source_file, &member_name, None);
        if let Some(AstRoot::Proc(proc)) = root {
            let alias = member_name;
            self.register(proc.clone(), &source_file, Some(&alias));
            return Some(proc);
        }
        None
    }

    pub fn load_directory(&mut self, directory: &Path, extensions: Option<&[&str]>) -> usize {
        let exts: Vec<String> = extensions
            .map(|e| e.iter().map(|x| x.to_lowercase()).collect())
            .unwrap_or_else(|| vec!["prc".into(), "proc".into(), "jcl".into()]);
        if !directory.is_dir() {
            return 0;
        }
        let mut count = 0;
        if let Ok(entries) = walkdir_simple(directory) {
            for fp in entries {
                if fp.is_file() {
                    let ext = fp
                        .extension()
                        .map(|e| e.to_string_lossy().to_lowercase())
                        .unwrap_or_default();
                    if exts.contains(&ext) {
                        if self.load_file(&fp).is_some() {
                            count += 1;
                        }
                    }
                }
            }
        }
        count
    }
}

fn walkdir_simple(root: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else {
                files.push(path);
            }
        }
    }
    Ok(files)
}
