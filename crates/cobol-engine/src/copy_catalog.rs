use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::parser::parse_cobol_source;

#[derive(Debug, Default)]
pub struct CopyCatalog {
    paths: HashMap<String, String>,
}

impl CopyCatalog {
    pub fn resolve(&self, name: &str) -> Option<&str> {
        self.paths.get(&name.to_uppercase()).map(|s| s.as_str())
    }

    pub fn load_file(&mut self, path: &Path) -> bool {
        let content = std::fs::read_to_string(path).unwrap_or_default();
        let (root, _) = parse_cobol_source(
            &content,
            &path.canonicalize().unwrap_or_else(|_| path.to_path_buf()).to_string_lossy(),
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
            self.paths.insert(key, resolved.to_string_lossy().into_owned());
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
                if ext == "cpy" {
                    if self.load_file(&fp) {
                        count += 1;
                    }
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
