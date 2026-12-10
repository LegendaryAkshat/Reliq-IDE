use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock, RwLock};

use rayon::prelude::*;

use reliq_config::hardware_limits;

use crate::{
    ExtensionStat, FilePreviewKind, FileResponse, RegisterResponse, SaveFileResponse, TreeFile,
    TreeGroup, TreeResponse, WorkspaceError, WorkspaceResponse, classify_file_preview,
};

static PROJECTS: OnceLock<RwLock<HashMap<String, ProjectCache>>> = OnceLock::new();

fn get_projects() -> &'static RwLock<HashMap<String, ProjectCache>> {
    PROJECTS.get_or_init(|| RwLock::new(HashMap::new()))
}

/// Bounded thread pool for filesystem indexing — avoids saturating low-core machines.
fn index_pool() -> &'static rayon::ThreadPool {
    static POOL: OnceLock<rayon::ThreadPool> = OnceLock::new();
    POOL.get_or_init(|| {
        let threads = hardware_limits().index_threads;
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .expect("index thread pool")
    })
}

fn max_file_bytes() -> u64 {
    hardware_limits().max_file_bytes
}

#[derive(Debug, Clone)]
pub struct FileEntry {
    pub name: String,
    pub relative_path: String,
    pub extension: String,
    pub size_bytes: u64,
    pub modified_ts: f64,
}

#[derive(Debug, Clone)]
pub struct IndexResult {
    pub root: String,
    pub files: Vec<FileEntry>,
    pub by_extension: HashMap<String, Vec<FileEntry>>,
    pub scan_seconds: f64,
    pub skipped_dirs: usize,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct ProjectCache {
    pub root: PathBuf,
    pub name: String,
    pub index: Option<IndexResult>,
    pub estate: Option<Arc<crate::EstateSnapshot>>,
    pub ignore_dirs: Vec<String>,
}

const DEFAULT_IGNORE_DIRS: &[&str] = &[
    ".git",
    ".cursor",
    ".vscode",
    ".idea",
    "__pycache__",
    "node_modules",
    ".venv",
    "venv",
    "env",
    "dist",
    "build",
    ".mypy_cache",
    ".pytest_cache",
    ".tox",
    "target",
    "bin",
    "obj",
    ".streamlit",
];

const COBOL_PRIORITY: &[&str] = &[
    "cbl", "cob", "cobol", "cpy", "sqb", "sqi", "sql", "jcl", "prc", "proc", "sh", "run", "bat",
    "py", "bms", "ddl", "dcl", "dbd", "psb", "csd", "mac", "asm",
];

fn get_extension_label(ext: &str) -> &'static str {
    match ext {
        "cpy" => "Copybook",
        "cbl" | "cob" => "COBOL Module",
        "cobol" => "COBOL Source",
        "sqb" => "COBOL Module with SQL (DB2)",
        "sqi" => "SQL Include (SQI)",
        "sql" => "SQL Script",
        "ddl" => "DB2 DDL",
        "dcl" => "DB2 Include (DCLGEN)",
        "jcl" => "JCL Job",
        "prc" | "proc" => "JCL Procedure",
        "bms" => "BMS Map",
        "mac" => "Assembler Macro",
        "asm" => "Assembler Module",
        "csd" => "CICS Resource Definition",
        "dbd" => "IMS DB Definition",
        "psb" => "IMS PSB",
        "ctl" => "Control File",
        "dat" => "Data File",
        "ps" => "Partitioned Sequential Data",
        "init" => "Init / Setup Script",
        "py" => "Python",
        "go" => "Go",
        "js" => "JavaScript",
        "ts" => "TypeScript",
        "json" => "JSON",
        "yaml" | "yml" => "YAML",
        "xml" => "XML",
        "html" => "HTML",
        "css" => "CSS",
        "md" => "Markdown",
        "sh" | "bash" => "Shell Script",
        "run" => "Run Script",
        "bat" => "Batch Script",
        "clc" => "Compile Listing / CLC",
        "prm" => "Parameter File",
        "pro" => "Procedure / Profile",
        "cfg" => "Configuration",
        "ini" => "INI Configuration",
        "vbs" => "VBScript",
        "hta" => "HTML Application (HTA)",
        "nmf" => "Name File",
        "nm2" => "Name File (NM2)",
        "str" => "Structure File",
        "dir" => "Directory Catalog",
        "idt" => "ID Table",
        "ixf" => "DB2 IXF Export",
        "idx" => "Index File",
        "ico" => "Icon",
        "exe" => "Executable",
        "xsd" => "XML Schema",
        "awk" => "AWK Script",
        "template" => "Template",
        "drawio" => "Diagram (Draw.io)",
        "zip" => "Archive",
        "txt" => "Text / Catalog",
        "gitignore" => "Git Ignore",
        "gitkeep" => "Git Keep",
        "png" | "jpg" | "jpeg" | "gif" | "svg" => "Image",
        "controlm" => "Control-M Scheduler",
        "ca7" => "CA-7 Scheduler",
        "" => "No Extension",
        _ => "",
    }
}

fn display_name(ext: &str) -> String {
    let label = get_extension_label(ext);
    let label_str = if label.is_empty() {
        if ext.is_empty() {
            "No Extension".to_string()
        } else {
            format!(".{}", ext)
        }
    } else {
        label.to_string()
    };
    if ext.is_empty() {
        label_str
    } else {
        format!("{} (.{})", label_str, ext)
    }
}

fn build_ignore_set(extra: Option<&[String]>) -> HashSet<String> {
    let mut set: HashSet<String> = DEFAULT_IGNORE_DIRS
        .iter()
        .map(|s| s.to_lowercase())
        .collect();
    if let Some(extra) = extra {
        for d in extra {
            let t = d.trim().to_lowercase();
            if !t.is_empty() {
                set.insert(t);
            }
        }
    }
    set
}

fn should_skip_dir(name: &str, ignore: &HashSet<String>) -> bool {
    ignore.contains(&name.to_lowercase()) || name.starts_with('.')
}

struct ScanBatch {
    entries: Vec<FileEntry>,
    skipped_dirs: usize,
    pending_dirs: Vec<PathBuf>,
}

fn scan_one_dir(directory: &Path, root: &Path, ignore: &HashSet<String>) -> ScanBatch {
    let mut entries = Vec::new();
    let mut pending_dirs = Vec::new();
    let mut skipped_dirs = 0;

    let Ok(read_dir) = std::fs::read_dir(directory) else {
        return ScanBatch {
            entries,
            skipped_dirs,
            pending_dirs,
        };
    };

    for entry in read_dir.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        let path = entry.path();
        if file_type.is_dir() {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if should_skip_dir(name, ignore) {
                skipped_dirs += 1;
            } else {
                pending_dirs.push(path);
            }
        } else if file_type.is_file() {
            let Ok(metadata) = entry.metadata() else {
                continue;
            };
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_string();
            let relative_path = path
                .strip_prefix(root)
                .map(|p| p.to_string_lossy().replace('\\', "/"))
                .unwrap_or_else(|_| path.to_string_lossy().to_string());
            let extension = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_lowercase();
            let modified_ts = metadata
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::SystemTime::UNIX_EPOCH).ok())
                .map(|d| d.as_secs_f64())
                .unwrap_or(0.0);
            entries.push(FileEntry {
                name,
                relative_path,
                extension,
                size_bytes: metadata.len(),
                modified_ts,
            });
        }
    }

    ScanBatch {
        entries,
        skipped_dirs,
        pending_dirs,
    }
}

pub fn index_codebase(
    root_path: &Path,
    ignore_dirs: Option<&[String]>,
) -> Result<IndexResult, WorkspaceError> {
    let root_path = root_path
        .canonicalize()
        .unwrap_or_else(|_| root_path.to_path_buf());
    if !root_path.is_dir() {
        return Err(WorkspaceError::OperationFailed(format!(
            "Not a directory: {}",
            root_path.display()
        )));
    }

    let ignore = build_ignore_set(ignore_dirs);
    let start = std::time::Instant::now();
    let mut frontier = vec![root_path.clone()];
    let mut all_files = Vec::new();
    let mut total_skipped = 0usize;

    index_pool().install(|| {
        while !frontier.is_empty() {
            let batches: Vec<ScanBatch> = frontier
                .par_iter()
                .map(|dir| scan_one_dir(dir, &root_path, &ignore))
                .collect();
            frontier.clear();
            for batch in batches {
                all_files.extend(batch.entries);
                total_skipped += batch.skipped_dirs;
                frontier.extend(batch.pending_dirs);
            }
        }
    });

    let mut by_extension: HashMap<String, Vec<FileEntry>> = HashMap::new();
    for file in &all_files {
        by_extension
            .entry(file.extension.clone())
            .or_default()
            .push(file.clone());
    }

    for list in by_extension.values_mut() {
        list.sort_by(|a, b| {
            a.relative_path
                .to_lowercase()
                .cmp(&b.relative_path.to_lowercase())
        });
    }

    Ok(IndexResult {
        root: root_path.to_string_lossy().to_string(),
        files: all_files,
        by_extension,
        scan_seconds: start.elapsed().as_secs_f64(),
        skipped_dirs: total_skipped,
    })
}

pub fn project_ignore_dirs(project_id: &str) -> Vec<String> {
    get_projects()
        .read()
        .ok()
        .and_then(|map| map.get(project_id).map(|c| c.ignore_dirs.clone()))
        .unwrap_or_default()
}

pub fn set_project_index(project_id: &str, index: IndexResult, ignore_dirs: Vec<String>) {
    if let Ok(mut map) = get_projects().write()
        && let Some(cache) = map.get_mut(project_id)
    {
        cache.index = Some(index);
        cache.ignore_dirs = ignore_dirs;
    }
}

pub fn invalidate_project_estate(project_id: &str) {
    if let Ok(mut map) = get_projects().write()
        && let Some(cache) = map.get_mut(project_id)
    {
        cache.estate = None;
    }
}

/// Strip Windows extended-length path prefixes (`\\?\` or mangled `\?\`).
fn strip_extended_path_prefix(mut path: &str) -> &str {
    while let Some(rest) = path
        .strip_prefix(r"\\?\")
        .or_else(|| path.strip_prefix(r"\?\"))
    {
        path = rest;
    }
    path
}

/// Remove optional `:line` suffix from a file path citation.
fn strip_line_suffix(path: &str) -> &str {
    if let Some(pos) = path.rfind(':') {
        let suffix = &path[pos + 1..];
        if !suffix.is_empty() && suffix.chars().all(|c| c.is_ascii_digit()) {
            return &path[..pos];
        }
    }
    path
}

/// Normalize a client/file API path before joining with project root.
fn normalize_request_path(root: &Path, rel: &str) -> String {
    let stripped = strip_line_suffix(strip_extended_path_prefix(rel.trim()));
    let path_slash = stripped.replace('\\', "/");
    let root_slash = strip_extended_path_prefix(&root.to_string_lossy())
        .replace('\\', "/")
        .trim_end_matches('/')
        .to_string();

    let path_lower = path_slash.to_lowercase();
    let root_lower = root_slash.to_lowercase();

    if path_lower == root_lower {
        return String::new();
    }
    let prefix = format!("{root_lower}/");
    if path_lower.starts_with(&prefix) {
        return path_slash[root_slash.len() + 1..].to_string();
    }

    stripped.to_string()
}

fn safe_path(root: &Path, rel: &str) -> Result<PathBuf, WorkspaceError> {
    let rel_normalized = normalize_request_path(root, rel);
    let rel_clean = rel_normalized.replace('\\', "/");
    let rel_clean = rel_clean.trim_start_matches('/');
    let full_path = root.join(rel_clean);

    let root_canon = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let full_canon = if full_path.exists() {
        full_path.canonicalize().unwrap_or(full_path.clone())
    } else {
        if let Some(parent) = full_path.parent() {
            let parent_canon = parent
                .canonicalize()
                .unwrap_or_else(|_| parent.to_path_buf());
            parent_canon.join(full_path.file_name().unwrap_or_default())
        } else {
            full_path.clone()
        }
    };

    if full_canon.starts_with(&root_canon) {
        Ok(full_canon)
    } else {
        Err(WorkspaceError::OperationFailed(
            "Path traversal detected".to_string(),
        ))
    }
}

/// Workspace service facade for project management.
#[derive(Debug, Clone)]
pub struct WorkspaceService {
    status: String,
}

impl WorkspaceService {
    pub fn new() -> Self {
        Self {
            status: String::from("ready"),
        }
    }

    pub fn status(&self) -> &str {
        &self.status
    }

    pub fn resolve_project(&self, project_id: &str) -> Result<PathBuf, WorkspaceError> {
        // 1. Check in-memory
        {
            let map = get_projects()
                .read()
                .map_err(|e| WorkspaceError::OperationFailed(e.to_string()))?;
            if let Some(cache) = map.get(project_id)
                && cache.root.is_dir()
            {
                return Ok(cache.root.clone());
            }
        }

        // 2. Load global registry from Documents/.reliq
        let mut reg_candidates = vec![reliq_config::registry_path()];
        let current_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let mut dirs_to_check = vec![current_dir.clone()];
        if let Some(parent) = current_dir.parent() {
            dirs_to_check.push(parent.to_path_buf());
            if let Some(grandparent) = parent.parent() {
                dirs_to_check.push(grandparent.to_path_buf());
            }
        }
        for base in dirs_to_check {
            reg_candidates.push(base.join(".codebase_explorer").join("api_projects.json"));
        }

        for reg_path in reg_candidates {
            if reg_path.is_file()
                && let Ok(content) = std::fs::read_to_string(&reg_path)
                && let Ok(data) = serde_json::from_str::<HashMap<String, String>>(&content)
                && let Some(p) = data.get(project_id)
            {
                let path = PathBuf::from(p);
                if path.is_dir() {
                    let mut map = get_projects()
                        .write()
                        .map_err(|e| WorkspaceError::OperationFailed(e.to_string()))?;
                    map.insert(
                        project_id.to_string(),
                        ProjectCache {
                            root: path.clone(),
                            name: path
                                .file_name()
                                .and_then(|n| n.to_str())
                                .unwrap_or("")
                                .to_string(),
                            index: None,
                            estate: None,
                            ignore_dirs: Vec::new(),
                        },
                    );
                    return Ok(path);
                }
            }
        }

        Err(WorkspaceError::OperationFailed(format!(
            "Unknown project_id: {}. Register first.",
            project_id
        )))
    }
    pub fn register_project(
        &self,
        root_path: PathBuf,
        name: String,
    ) -> Result<RegisterResponse, WorkspaceError> {
        let root_path = reliq_config::normalize_register_path(root_path);
        let _ = reliq_config::ensure_dir(&reliq_config::reliq_documents_dir());
        if !root_path.exists() {
            let _ = std::fs::create_dir_all(&root_path);
            let cobol_dir = root_path.join("COBOL");
            let jcl_dir = root_path.join("JCL");
            let _ = std::fs::create_dir_all(&cobol_dir);
            let _ = std::fs::create_dir_all(&jcl_dir);

            let hello_cbl = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. HELLO.\n       PROCEDURE DIVISION.\n           DISPLAY 'HELLO WORLD'.\n           STOP RUN.\n";
            let customer_cbl = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. CUSTOMER.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 WS-NAME PIC X(20) VALUE 'JOHN DOE'.\n       PROCEDURE DIVISION.\n           DISPLAY 'CUSTOMER: ' WS-NAME.\n           STOP RUN.\n";
            let compile_jcl = "//COBCOMP JOB (ACCT),CLASS=A,MSGCLASS=X\n//COBOL   EXEC PGM=IGYCRCTL\n//SYSPRINT DD SYSOUT=*\n//SYSIN    DD *\n    DISPLAY 'COMPILING...'\n/*\n";

            let _ = std::fs::write(cobol_dir.join("HELLO.cbl"), hello_cbl);
            let _ = std::fs::write(cobol_dir.join("CUSTOMER.cbl"), customer_cbl);
            let _ = std::fs::write(jcl_dir.join("COMPILE.jcl"), compile_jcl);
        }

        let resolved_path = root_path
            .canonicalize()
            .map_err(|e| WorkspaceError::OperationFailed(format!("Invalid path: {e}")))?;
        if !resolved_path.is_dir() {
            return Err(WorkspaceError::OperationFailed(format!(
                "Not a directory: {:?}",
                resolved_path
            )));
        }
        let pid = uuid::Uuid::new_v5(
            &uuid::Uuid::NAMESPACE_URL,
            resolved_path.to_string_lossy().as_bytes(),
        )
        .to_string();
        let project_name = if name.is_empty() {
            resolved_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_string()
        } else {
            name
        };

        // Update in-memory map
        {
            let mut map = get_projects()
                .write()
                .map_err(|e| WorkspaceError::OperationFailed(e.to_string()))?;
            map.insert(
                pid.clone(),
                ProjectCache {
                    root: resolved_path.clone(),
                    name: project_name.clone(),
                    index: None,
                    estate: None,
                    ignore_dirs: Vec::new(),
                },
            );
        }

        // Persist to global registry under Documents/.reliq
        let reg_path = reliq_config::registry_path();
        if let Some(parent) = reg_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }

        let mut existing: HashMap<String, String> = HashMap::new();
        if reg_path.is_file()
            && let Ok(content) = std::fs::read_to_string(&reg_path)
            && let Ok(parsed) = serde_json::from_str::<HashMap<String, String>>(&content)
        {
            existing = parsed;
        }
        existing.insert(pid.clone(), resolved_path.to_string_lossy().to_string());
        if let Ok(serialized) = serde_json::to_string_pretty(&existing) {
            let _ = std::fs::write(&reg_path, serialized);
        }

        Ok(RegisterResponse {
            project_id: pid,
            name: project_name,
            root_path: resolved_path.to_string_lossy().to_string(),
            status: "active".to_string(),
        })
    }

    pub fn get_workspace(&self, project_id: &str) -> Result<WorkspaceResponse, WorkspaceError> {
        let root = self.resolve_project(project_id)?;

        // Get or index codebase
        let index = {
            let mut map = get_projects()
                .write()
                .map_err(|e| WorkspaceError::OperationFailed(e.to_string()))?;
            let cache = map.get_mut(project_id).ok_or_else(|| {
                WorkspaceError::OperationFailed("Project not found in cache".to_string())
            })?;
            if cache.index.is_none() {
                return Err(WorkspaceError::OperationFailed(
                    "Index not loaded. Open workspace or reindex first.".to_string(),
                ));
            }
            cache.index.clone().unwrap()
        };

        // Build sorted extension keys
        let mut ext_keys: Vec<String> = index.by_extension.keys().cloned().collect();
        ext_keys.sort_by(|a, b| {
            let a_priority = COBOL_PRIORITY.iter().position(|&x| x == a);
            let b_priority = COBOL_PRIORITY.iter().position(|&x| x == b);

            let a_rank = if a_priority.is_some() { 0 } else { 1 };
            let b_rank = if b_priority.is_some() { 0 } else { 1 };

            if a_rank != b_rank {
                return a_rank.cmp(&b_rank);
            }

            if a_rank == 0 {
                let a_pos = a_priority.unwrap();
                let b_pos = b_priority.unwrap();
                if a_pos != b_pos {
                    return a_pos.cmp(&b_pos);
                }
            }

            let a_count = index.by_extension.get(a).map(|v| v.len()).unwrap_or(0);
            let b_count = index.by_extension.get(b).map(|v| v.len()).unwrap_or(0);

            if a_count != b_count {
                return b_count.cmp(&a_count); // Descending count
            }

            a.cmp(b)
        });

        let extensions: Vec<ExtensionStat> = ext_keys
            .into_iter()
            .map(|ext| {
                let count = index.by_extension.get(&ext).map(|v| v.len()).unwrap_or(0);
                ExtensionStat {
                    label: display_name(&ext),
                    ext,
                    count,
                }
            })
            .collect();

        let cache_stats = HashMap::new();

        Ok(WorkspaceResponse {
            project_id: project_id.to_string(),
            root_path: root.to_string_lossy().to_string(),
            file_count: index.files.len(),
            extension_count: index.by_extension.len(),
            scan_seconds: index.scan_seconds,
            extensions,
            cache: cache_stats,
        })
    }

    pub fn get_tree(
        &self,
        project_id: &str,
        ext: Option<String>,
    ) -> Result<TreeResponse, WorkspaceError> {
        let _root = self.resolve_project(project_id)?;

        // Get or index codebase
        let index = {
            let mut map = get_projects()
                .write()
                .map_err(|e| WorkspaceError::OperationFailed(e.to_string()))?;
            let cache = map.get_mut(project_id).ok_or_else(|| {
                WorkspaceError::OperationFailed("Project not found in cache".to_string())
            })?;
            if cache.index.is_none() {
                return Err(WorkspaceError::OperationFailed(
                    "Index not loaded. Open workspace or reindex first.".to_string(),
                ));
            }
            cache.index.clone().unwrap()
        };

        // Sort and select keys
        let mut ext_keys: Vec<String> = if let Some(ref e) = ext {
            vec![e.clone()]
        } else {
            index.by_extension.keys().cloned().collect()
        };

        if ext.is_none() {
            ext_keys.sort_by(|a, b| {
                let a_priority = COBOL_PRIORITY.iter().position(|&x| x == a);
                let b_priority = COBOL_PRIORITY.iter().position(|&x| x == b);

                let a_rank = if a_priority.is_some() { 0 } else { 1 };
                let b_rank = if b_priority.is_some() { 0 } else { 1 };

                if a_rank != b_rank {
                    return a_rank.cmp(&b_rank);
                }

                if a_rank == 0 {
                    let a_pos = a_priority.unwrap();
                    let b_pos = b_priority.unwrap();
                    if a_pos != b_pos {
                        return a_pos.cmp(&b_pos);
                    }
                }

                let a_count = index.by_extension.get(a).map(|v| v.len()).unwrap_or(0);
                let b_count = index.by_extension.get(b).map(|v| v.len()).unwrap_or(0);

                if a_count != b_count {
                    return b_count.cmp(&a_count);
                }

                a.cmp(b)
            });
        }

        let mut groups = Vec::new();
        for key in ext_keys {
            if let Some(entries) = index.by_extension.get(&key) {
                let files: Vec<TreeFile> = entries
                    .iter()
                    .map(|e| TreeFile {
                        name: e.name.clone(),
                        path: e.relative_path.clone(),
                        size_bytes: e.size_bytes,
                        modified_ts: e.modified_ts,
                    })
                    .collect();

                groups.push(TreeGroup {
                    label: display_name(&key),
                    ext: key,
                    files,
                });
            }
        }

        Ok(TreeResponse { groups })
    }

    pub fn get_file(
        &self,
        project_id: &str,
        file_path: &str,
    ) -> Result<FileResponse, WorkspaceError> {
        let root = self.resolve_project(project_id)?;
        let full = safe_path(&root, file_path)?;

        if !full.is_file() {
            return Err(WorkspaceError::OperationFailed(format!(
                "File not found: {file_path}"
            )));
        }

        let meta = std::fs::metadata(&full)
            .map_err(|e| WorkspaceError::OperationFailed(format!("Failed to read file: {e}")))?;
        let size_bytes = meta.len();
        let limit = max_file_bytes();
        let truncated = size_bytes > limit;
        let read_len = size_bytes.min(limit) as usize;

        let data = if truncated {
            use std::io::Read;
            let mut f = std::fs::File::open(&full).map_err(|e| {
                WorkspaceError::OperationFailed(format!("Failed to read file: {e}"))
            })?;
            let mut buf = vec![0u8; read_len];
            f.read_exact(&mut buf).map_err(|e| {
                WorkspaceError::OperationFailed(format!("Failed to read file: {e}"))
            })?;
            buf
        } else {
            std::fs::read(&full)
                .map_err(|e| WorkspaceError::OperationFailed(format!("Failed to read file: {e}")))?
        };

        let extension = full
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();

        let classified = classify_file_preview(&data, &extension);

        let (content, encoding, line_count, preview, mime_type, content_base64) =
            match classified.kind {
                FilePreviewKind::Image => (
                    String::new(),
                    "base64".to_string(),
                    0,
                    classified.kind.as_str().to_string(),
                    classified.mime_type,
                    classified.content_base64,
                ),
                FilePreviewKind::Binary => (
                    String::new(),
                    "binary".to_string(),
                    0,
                    classified.kind.as_str().to_string(),
                    None,
                    None,
                ),
                FilePreviewKind::Text => {
                    let mut text = String::from_utf8_lossy(&data).to_string();
                    if truncated {
                        text.push_str(&reliq_config::file_truncation_notice(limit));
                    }
                    let normalized: String = text
                        .replace("\r\n", "\n")
                        .replace('\r', "\n")
                        .split('\n')
                        .map(|line| line.trim_end())
                        .collect::<Vec<&str>>()
                        .join("\n");
                    let line_count = normalized.split('\n').count();
                    (
                        normalized,
                        "utf-8".to_string(),
                        line_count,
                        classified.kind.as_str().to_string(),
                        None,
                        None,
                    )
                }
            };

        Ok(FileResponse {
            path: file_path.to_string(),
            name: full
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_string(),
            extension: extension.clone(),
            label: get_extension_label(&extension).to_string(),
            content,
            encoding,
            size_bytes,
            line_count,
            preview,
            mime_type,
            content_base64,
        })
    }

    pub fn save_file(
        &self,
        project_id: &str,
        file_path: &str,
        content: &str,
    ) -> Result<SaveFileResponse, WorkspaceError> {
        let root = self.resolve_project(project_id)?;
        let full = safe_path(&root, file_path)?;

        if let Some(parent) = full.parent() {
            let _ = std::fs::create_dir_all(parent);
        }

        std::fs::write(&full, content)
            .map_err(|e| WorkspaceError::OperationFailed(format!("Failed to write file: {e}")))?;

        // Invalidate the index cache
        {
            let mut map = get_projects()
                .write()
                .map_err(|e| WorkspaceError::OperationFailed(e.to_string()))?;
            if let Some(cache) = map.get_mut(project_id) {
                cache.index = None;
            }
        }

        let line_count = content.split('\n').count();
        Ok(SaveFileResponse {
            path: file_path.to_string(),
            saved: true,
            line_count,
        })
    }

    pub fn cache_estate(
        &self,
        project_id: &str,
        mut snap: crate::EstateSnapshot,
    ) -> Result<(), WorkspaceError> {
        snap.rebuild_adjacency();
        let mut map = get_projects()
            .write()
            .map_err(|e| WorkspaceError::OperationFailed(e.to_string()))?;
        if let Some(cache) = map.get_mut(project_id) {
            cache.estate = Some(Arc::new(snap));
        }
        Ok(())
    }

    pub fn ensure_index(&self, project_id: &str) -> Result<IndexResult, WorkspaceError> {
        let _root = self.resolve_project(project_id)?;
        let map = get_projects()
            .read()
            .map_err(|e| WorkspaceError::OperationFailed(e.to_string()))?;
        let cache = map.get(project_id).ok_or_else(|| {
            WorkspaceError::OperationFailed("Project not found in cache".to_string())
        })?;
        cache
            .index
            .clone()
            .ok_or_else(|| WorkspaceError::OperationFailed("Index not loaded.".to_string()))
    }

    fn load_estate_from_json(root: &Path) -> Option<crate::EstateSnapshot> {
        let json_path = reliq_config::project_data_dir(root).join("estate_knowledge.json");
        if !json_path.is_file() {
            return None;
        }
        let content = std::fs::read_to_string(&json_path).ok()?;
        let mut snap: crate::EstateSnapshot = serde_json::from_str(&content).ok()?;
        if snap.entities.is_empty() {
            return None;
        }
        snap.rebuild_adjacency();
        Some(snap)
    }

    pub fn build_estate(
        &self,
        project_id: &str,
        force: bool,
    ) -> Result<Arc<crate::EstateSnapshot>, WorkspaceError> {
        let _ = force;
        self.get_estate(project_id)
    }

    /// Borrow-style access without cloning the snapshot.
    pub fn with_estate<R>(
        &self,
        project_id: &str,
        f: impl FnOnce(&crate::EstateSnapshot) -> R,
    ) -> Result<R, WorkspaceError> {
        let snap = self.get_estate(project_id)?;
        Ok(f(&snap))
    }

    /// Returns a shared handle to the cached estate (no deep clone on hit).
    pub fn get_estate(
        &self,
        project_id: &str,
    ) -> Result<Arc<crate::EstateSnapshot>, WorkspaceError> {
        {
            let map = get_projects()
                .read()
                .map_err(|e| WorkspaceError::OperationFailed(e.to_string()))?;
            if let Some(cache) = map.get(project_id)
                && let Some(ref est) = cache.estate
            {
                return Ok(Arc::clone(est));
            }
        }

        let root = self.resolve_project(project_id)?;
        if let Some(snap) = Self::load_estate_from_json(&root) {
            let arc = Arc::new(snap);
            self.cache_estate_arc(project_id, Arc::clone(&arc))?;
            return Ok(arc);
        }

        Err(WorkspaceError::OperationFailed(
            "Estate not built yet. POST /estate/build first.".to_string(),
        ))
    }

    fn cache_estate_arc(
        &self,
        project_id: &str,
        snap: Arc<crate::EstateSnapshot>,
    ) -> Result<(), WorkspaceError> {
        let mut map = get_projects()
            .write()
            .map_err(|e| WorkspaceError::OperationFailed(e.to_string()))?;
        if let Some(cache) = map.get_mut(project_id) {
            cache.estate = Some(snap);
        }
        Ok(())
    }

    pub fn reindex(
        &self,
        project_id: &str,
        extra_ignore: Option<Vec<String>>,
    ) -> Result<IndexResult, WorkspaceError> {
        let root = self.resolve_project(project_id)?;
        let ignore = extra_ignore.unwrap_or_else(|| project_ignore_dirs(project_id));
        let ignore_slice = if ignore.is_empty() {
            None
        } else {
            Some(ignore.as_slice())
        };
        index_codebase(&root, ignore_slice)
    }

    pub fn file_references(
        &self,
        project_id: &str,
        file_path: &str,
    ) -> Result<serde_json::Value, WorkspaceError> {
        let store = self.get_estate(project_id)?;
        let root = self.resolve_project(project_id)?;
        let ext = std::path::Path::new(file_path)
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();
        let name = std::path::Path::new(file_path)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_uppercase();

        let preferred_kind = match ext.as_str() {
            "cpy" | "copy" => Some("copybook"),
            "prc" | "proc" => Some("jcl_proc"),
            "jcl" => Some("jcl_job"),
            "cbl" | "cob" | "cobol" | "sqb" => Some("program"),
            _ => None,
        };

        let mut eid = preferred_kind
            .map(|kind| crate::entity_id(kind, &name))
            .filter(|id| store.entities.contains_key(id))
            .or_else(|| {
                store
                    .entities
                    .values()
                    .find(|e| e.name.eq_ignore_ascii_case(&name))
                    .map(|e| e.id.clone())
            })
            .unwrap_or_else(|| crate::entity_id(preferred_kind.unwrap_or("program"), &name));

        let index = self.ensure_index(project_id).ok();
        let used_by = crate::used_by_to_json(&crate::collect_file_used_by(
            Some(&store),
            index.as_ref(),
            &root,
            file_path,
            &ext,
        ));

        if !store.entities.contains_key(&eid)
            && let Some(ent) = crate::store::find_entity_by_name(&store, &name)
        {
            eid = ent.id.clone();
        }

        if !store.entities.contains_key(&eid) {
            return Ok(serde_json::json!({
                "path": file_path,
                "entity": null,
                "dependents": [],
                "dependencies": [],
                "used_by": used_by,
            }));
        }

        let entity = &store.entities[&eid];
        let deps: Vec<serde_json::Value> = crate::dependencies_of(&store, &eid)
            .iter()
            .filter_map(|edge| store.entities.get(&edge.to_id))
            .take(50)
            .map(crate::EstateQueryEngine::entity_to_json)
            .collect();
        let dependents: Vec<serde_json::Value> = crate::dependents_of(&store, &eid)
            .iter()
            .filter_map(|edge| store.entities.get(&edge.from_id))
            .take(50)
            .map(crate::EstateQueryEngine::entity_to_json)
            .collect();

        Ok(serde_json::json!({
            "path": file_path,
            "entity": crate::EstateQueryEngine::entity_to_json(entity),
            "dependents": dependents,
            "dependencies": deps,
            "used_by": used_by,
        }))
    }

    pub fn persist_estate(
        &self,
        project_id: &str,
        snap: &crate::EstateSnapshot,
    ) -> Result<(), WorkspaceError> {
        let root = self.resolve_project(project_id)?;
        let db_path = reliq_config::project_data_dir(&root).join("estate_knowledge.json");
        if let Some(parent) = db_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(serialized) = serde_json::to_string_pretty(snap) {
            std::fs::write(&db_path, serialized)
                .map_err(|e| WorkspaceError::OperationFailed(e.to_string()))?;
        }
        let mut owned = snap.clone();
        owned.rebuild_adjacency();
        let mut map = get_projects()
            .write()
            .map_err(|e| WorkspaceError::OperationFailed(e.to_string()))?;
        if let Some(cache) = map.get_mut(project_id) {
            cache.estate = Some(Arc::new(owned));
        }
        Ok(())
    }
}

impl Default for WorkspaceService {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod path_tests {
    use super::*;
    use std::fs;

    #[test]
    fn strip_extended_path_prefix_removes_windows_prefixes() {
        assert_eq!(
            strip_extended_path_prefix(r"\\?\C:\demo\file.cbl"),
            r"C:\demo\file.cbl"
        );
        assert_eq!(
            strip_extended_path_prefix(r"\?\C:\demo\file.cbl"),
            r"C:\demo\file.cbl"
        );
    }

    #[test]
    fn normalize_request_path_maps_absolute_under_root_to_relative() {
        let temp_dir =
            std::env::temp_dir().join(format!("reliq_path_test_{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(temp_dir.join("app/cbl")).unwrap();
        let file = temp_dir.join("app/cbl/HELLO.cbl");
        fs::write(&file, "       IDENTIFICATION DIVISION.\n").unwrap();

        let root = temp_dir.canonicalize().unwrap();
        let root_owned = root.to_string_lossy().into_owned();
        let root_str = strip_extended_path_prefix(&root_owned);
        let abs = format!(r"{root_str}\app\cbl\HELLO.cbl");
        let normalized = normalize_request_path(&root, &abs);
        assert_eq!(normalized.replace('\\', "/"), "app/cbl/HELLO.cbl");

        let extended = format!(r"\\?\{abs}");
        let normalized_ext = normalize_request_path(&root, &extended);
        assert_eq!(normalized_ext.replace('\\', "/"), "app/cbl/HELLO.cbl");

        let with_line = format!(r"\?\{abs}:42");
        let normalized_line = normalize_request_path(&root, &with_line);
        assert_eq!(normalized_line.replace('\\', "/"), "app/cbl/HELLO.cbl");

        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn safe_path_resolves_extended_absolute_path() {
        let temp_dir =
            std::env::temp_dir().join(format!("reliq_safe_path_{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(temp_dir.join("app/cbl")).unwrap();
        let file = temp_dir.join("app/cbl/HELLO.cbl");
        fs::write(&file, "       IDENTIFICATION DIVISION.\n").unwrap();

        let root = temp_dir.canonicalize().unwrap();
        let root_owned = root.to_string_lossy().into_owned();
        let root_str = strip_extended_path_prefix(&root_owned);
        let request = format!(r"\?\{root_str}\app\cbl\HELLO.cbl:10");
        let resolved = safe_path(&root, &request).unwrap();
        assert!(resolved.is_file());

        let _ = fs::remove_dir_all(&temp_dir);
    }
}
