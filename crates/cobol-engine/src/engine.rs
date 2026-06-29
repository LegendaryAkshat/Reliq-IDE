use std::path::{Path, PathBuf};

use crate::analyzers::extract_business_rules;
use crate::copy_catalog::CopyCatalog;
use crate::graph_builder::{build_copybook_graph, build_graph};
use crate::models::AstRoot;
use crate::output::{AnalysisResult, ProgramSummary};
use crate::parser::parse_cobol_source;

pub const COBOL_EXTENSIONS: &[&str] = &["cbl", "cob", "cobol", "sqb", "cpy"];

/// Enterprise-grade deterministic COBOL static analysis engine.
pub struct COBOLAnalysisEngine {
    pub catalog: CopyCatalog,
    copy_search_paths: Vec<PathBuf>,
}

impl Default for COBOLAnalysisEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl COBOLAnalysisEngine {
    pub fn new() -> Self {
        Self {
            catalog: CopyCatalog::default(),
            copy_search_paths: Vec::new(),
        }
    }

    /// Register a copybook library directory or single file. Returns count loaded.
    pub fn add_copy_library(&mut self, path: impl AsRef<Path>) -> usize {
        let p = path.as_ref();
        self.copy_search_paths.push(p.to_path_buf());
        if p.is_dir() {
            self.catalog.load_directory(p)
        } else if p.is_file() {
            if self.catalog.load_file(p) {
                1
            } else {
                0
            }
        } else {
            0
        }
    }

    pub fn analyze_source(
        &self,
        content: &str,
        source_file: &str,
        member_name: &str,
        is_copybook: Option<bool>,
    ) -> AnalysisResult {
        let mut result = AnalysisResult::default();
        let ext = Path::new(source_file)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();
        let is_cb = is_copybook.unwrap_or(ext == "cpy");

        let (root, errors) = parse_cobol_source(
            content,
            source_file,
            member_name,
            Some(&self.catalog),
            is_cb,
        );
        result.errors.extend(errors);

        match root {
            AstRoot::Copybook(cb) => {
                result.copybooks.push(cb);
                if let Some(cb) = result.copybooks.last() {
                    result.graph = build_copybook_graph(cb, source_file);
                }
            }
            AstRoot::Program(prog) => {
                let rules = extract_business_rules(&prog);
                result.summaries.push(ProgramSummary::from_program(
                    &prog,
                    source_file,
                    &rules,
                ));
                result.graph = build_graph(&prog, source_file);
                result.programs.push(prog);
            }
        }

        result
    }

    pub fn analyze_file(&self, path: impl AsRef<Path>) -> AnalysisResult {
        let p = path.as_ref();
        let content = std::fs::read_to_string(p).unwrap_or_default();
        let ext = p
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();
        let source_file = p
            .canonicalize()
            .unwrap_or_else(|_| p.to_path_buf())
            .to_string_lossy()
            .into_owned();
        let member_name = p
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        self.analyze_source(&content, &source_file, &member_name, Some(ext == "cpy"))
    }
}
