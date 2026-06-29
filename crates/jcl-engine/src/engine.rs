//! JCL Static Analysis Engine — main orchestrator.

use std::path::{Path, PathBuf};

use crate::graph_builder::{build_graph, merge_graphs};
use crate::include_catalog::IncludeCatalog;
use crate::models::ast::JobNode;
use crate::models::output::{AnalysisResult, JobSummary, StepSummary};
use crate::parser::ast_builder::{parse_jcl_source, AstRoot};
use crate::proc_catalog::ProcCatalog;
use crate::proc_expander::expand_job_procs_or_resolve;
use crate::symbolic::resolve_proc_symbolics;

pub struct JCLAnalysisEngine {
    pub catalog: ProcCatalog,
    pub include_catalog: IncludeCatalog,
    proc_search_paths: Vec<PathBuf>,
    include_search_paths: Vec<PathBuf>,
}

impl Default for JCLAnalysisEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl JCLAnalysisEngine {
    pub fn new() -> Self {
        Self {
            catalog: ProcCatalog::new(),
            include_catalog: IncludeCatalog::new(),
            proc_search_paths: Vec::new(),
            include_search_paths: Vec::new(),
        }
    }

    /// Register a PROC library directory or file. Returns count of PROCs loaded.
    pub fn add_proc_library(&mut self, path: impl AsRef<Path>) -> usize {
        let p = path.as_ref().to_path_buf();
        self.proc_search_paths.push(p.clone());
        if p.is_dir() {
            self.catalog.load_directory(&p, None)
        } else if p.is_file() {
            if self.catalog.load_file(&p).is_some() {
                1
            } else {
                0
            }
        } else {
            0
        }
    }

    /// Register an INCLUDE member library directory or file.
    pub fn add_include_library(&mut self, path: impl AsRef<Path>) -> usize {
        let p = path.as_ref().to_path_buf();
        self.include_search_paths.push(p.clone());
        if p.is_dir() {
            self.include_catalog.load_directory(&p, None)
        } else if p.is_file() {
            if self.include_catalog.load_file(&p) {
                1
            } else {
                0
            }
        } else {
            0
        }
    }

    pub fn preload_root(&mut self, root: &Path) {
        for search in self.proc_search_paths.clone() {
            if search.is_dir() {
                self.catalog.load_directory(&search, None);
            }
        }
        for search in self.include_search_paths.clone() {
            if search.is_dir() {
                self.include_catalog.load_directory(&search, None);
            }
        }
        if let Ok(files) = walkdir_simple(root) {
            for fp in files {
                if !fp.is_file() {
                    continue;
                }
                let ext = fp
                    .extension()
                    .map(|e| e.to_string_lossy().to_lowercase())
                    .unwrap_or_default();
                if matches!(ext.as_str(), "prc" | "proc") {
                    self.catalog.load_file(&fp);
                }
            }
        }
    }

    pub fn analyze_source(
        &mut self,
        content: &str,
        source_file: &str,
        member_name: &str,
    ) -> AnalysisResult {
        self.analyze_source_with_options(content, source_file, member_name, true)
    }

    pub fn analyze_source_with_options(
        &mut self,
        content: &str,
        source_file: &str,
        member_name: &str,
        expand_procs: bool,
    ) -> AnalysisResult {
        let mut result = AnalysisResult::default();
        let (root, errors) = parse_jcl_source(
            content,
            source_file,
            member_name,
            Some(&self.include_catalog),
        );
        result.errors.extend(errors);

        match root {
            Some(AstRoot::Proc(mut proc)) => {
                resolve_proc_symbolics(&mut proc, None);
                self.catalog.register(proc.clone(), source_file, None);
                result.procs.push(proc);
            }
            Some(AstRoot::Job(mut job)) => {
                expand_job_procs_or_resolve(&mut job, &self.catalog, expand_procs);
                result.jobs.push(job.clone());
                result.summaries.push(build_job_summary(&job, source_file));
                result.graph = build_graph(&job, source_file);
            }
            None => {
                result
                    .errors
                    .push("Unable to parse JCL — no JOB statement found".to_string());
            }
        }

        result
    }

    pub fn analyze_file(&mut self, path: impl AsRef<Path>) -> AnalysisResult {
        let p = path.as_ref();
        let content = std::fs::read_to_string(p).unwrap_or_default();
        let resolved = p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
        let source_file = resolved.to_string_lossy().to_string();
        let member_name = p
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        self.analyze_source(&content, &source_file, &member_name)
    }

    pub fn analyze_directory(
        &mut self,
        directory: impl AsRef<Path>,
        extensions: Option<&[&str]>,
    ) -> AnalysisResult {
        let exts: Vec<String> = extensions
            .map(|e| e.iter().map(|x| x.to_lowercase()).collect())
            .unwrap_or_else(|| vec!["jcl".into(), "prc".into(), "proc".into()]);
        let root = directory.as_ref();
        let mut merged = AnalysisResult::default();

        self.preload_root(root);

        if let Ok(files) = walkdir_simple(root) {
            let mut graphs = Vec::new();
            let mut file_paths: Vec<PathBuf> = files
                .into_iter()
                .filter(|fp| {
                    fp.is_file()
                        && fp
                            .extension()
                            .map(|e| exts.contains(&e.to_string_lossy().to_lowercase()))
                            .unwrap_or(false)
                })
                .collect();
            file_paths.sort();
            for fp in file_paths {
                let partial = self.analyze_file(&fp);
                merged.jobs.extend(partial.jobs);
                merged.procs.extend(partial.procs);
                merged.summaries.extend(partial.summaries);
                merged.errors.extend(partial.errors);
                if !partial.graph.nodes.is_empty() {
                    graphs.push(partial.graph);
                }
            }
            merged.graph = if graphs.is_empty() {
                merged.graph
            } else {
                merge_graphs(&graphs)
            };
        }

        merged
    }
}

fn build_job_summary(job: &JobNode, source_file: &str) -> JobSummary {
    let steps: Vec<StepSummary> = job
        .steps
        .iter()
        .map(|s| StepSummary {
            step: s.name.clone(),
            program: s.exec_node.pgm.clone(),
            proc: s.exec_node.proc.clone().or(s.original_proc.clone()),
            datasets: s
                .exec_node
                .dds
                .iter()
                .filter_map(|d| d.dsn.clone())
                .collect(),
            ..Default::default()
        })
        .collect();
    JobSummary {
        job: job.name.clone(),
        source_file: source_file.to_string(),
        steps,
        metadata: serde_json::Value::Object(Default::default()),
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
