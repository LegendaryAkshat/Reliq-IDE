//! INCLUDE member catalog for JCL INCLUDE MEMBER= resolution.

use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Default)]
pub struct IncludeCatalog {
    members: HashMap<String, String>,
    sources: HashMap<String, String>,
}

impl IncludeCatalog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, member_name: &str, content: String, source_file: &str) {
        let key = member_name.to_uppercase();
        self.members.insert(key.clone(), content);
        if !source_file.is_empty() {
            self.sources.insert(key, source_file.to_string());
        }
    }

    pub fn get(&self, member_name: &str) -> Option<&str> {
        self.members
            .get(&member_name.to_uppercase())
            .map(|s| s.as_str())
    }

    pub fn get_source(&self, member_name: &str) -> String {
        self.sources
            .get(&member_name.to_uppercase())
            .cloned()
            .unwrap_or_default()
    }

    pub fn load_file(&mut self, path: &Path) -> bool {
        if !path.is_file() {
            return false;
        }
        let content = std::fs::read_to_string(path).unwrap_or_default();
        let stem = path
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        let source = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        self.register(&stem, content, &source.to_string_lossy());
        true
    }

    pub fn load_directory(&mut self, directory: &Path, extensions: Option<&[&str]>) -> usize {
        let exts: Vec<String> = extensions
            .map(|e| e.iter().map(|x| x.to_lowercase()).collect())
            .unwrap_or_else(|| {
                vec![
                    "jcl".into(),
                    "inc".into(),
                    "include".into(),
                    "txt".into(),
                    "".into(),
                ]
            });
        let mut count = 0;
        if !directory.is_dir() {
            return 0;
        }
        let mut stack = vec![directory.to_path_buf()];
        while let Some(dir) = stack.pop() {
            let Ok(entries) = std::fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.is_file() {
                    let ext = path
                        .extension()
                        .map(|e| e.to_string_lossy().to_lowercase())
                        .unwrap_or_default();
                    if exts.contains(&ext)
                        && self.load_file(&path) {
                            count += 1;
                        }
                }
            }
        }
        count
    }

    pub fn names(&self) -> Vec<String> {
        let mut keys: Vec<String> = self.members.keys().cloned().collect();
        keys.sort();
        keys
    }

    pub fn is_empty(&self) -> bool {
        self.members.is_empty()
    }
}
