use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{dependencies_of, dependents_of, entity_id, EstateEntity, EstateSnapshot, FileEntry, IndexResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsedByEntry {
    pub name: String,
    pub kind: String,
    pub path: Option<String>,
    pub rel_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<usize>,
}

static COPY_REF: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\bCOPY\s+([A-Z0-9][A-Z0-9_-]*)\.?").unwrap());
static JCL_PROC_EQ: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\bPROC\s*=\s*([A-Z0-9][A-Z0-9_-]*)").unwrap());
static JCL_EXEC_POS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)//\S+\s+EXEC\s+([A-Z0-9][A-Z0-9_-]*)").unwrap());

const COBOL_SCAN_EXTS: &[&str] = &["cbl", "cob", "cobol", "sqb", "cpy"];
const JCL_SCAN_EXTS: &[&str] = &["jcl"];

fn file_stem_upper(path: &str) -> String {
    Path::new(path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_uppercase()
}

fn entity_kind_for_extension(ext: &str) -> Option<&'static str> {
    match ext.to_lowercase().as_str() {
        "cpy" | "copy" => Some("copybook"),
        "prc" | "proc" => Some("jcl_proc"),
        _ => None,
    }
}

fn acceptable_user_kinds(entity_kind: &str) -> &'static [&'static str] {
    match entity_kind {
        "copybook" => &["program"],
        "jcl_proc" => &["jcl_job"],
        _ => &[],
    }
}

fn resolve_entity_id(store: &EstateSnapshot, entity_kind: &str, name: &str) -> Option<String> {
    let eid = entity_id(entity_kind, name);
    if store.entities.contains_key(&eid) {
        return Some(eid);
    }
    store
        .entities
        .values()
        .find(|e| e.kind == entity_kind && e.name.eq_ignore_ascii_case(name))
        .map(|e| e.id.clone())
}

fn parent_job_for_step(store: &EstateSnapshot, step: &EstateEntity) -> Option<EstateEntity> {
    for edge in dependencies_of(store, &step.id) {
        if let Some(parent) = store.entities.get(&edge.from_id) {
            if parent.kind == "jcl_job" {
                return Some(parent.clone());
            }
        }
    }
    None
}

fn path_from_source_file(root: &Path, source_file: &str) -> Option<String> {
    if source_file.is_empty() {
        return None;
    }
    let src = source_file.replace('\\', "/");
    let root_str = root.to_string_lossy().replace('\\', "/");
    let root_prefix = root_str.trim_end_matches('/');
    if let Some(rest) = src.strip_prefix(&format!("{root_prefix}/")) {
        return Some(rest.to_string());
    }
    if let Ok(rel) = PathBuf::from(&src).strip_prefix(root) {
        return Some(rel.to_string_lossy().replace('\\', "/"));
    }
    Some(src.trim_start_matches('/').to_string())
}

fn infer_user_from_source(source_file: &str) -> Option<(String, String)> {
    let path = Path::new(source_file);
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    let name = path.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_uppercase();
    if name.is_empty() {
        return None;
    }
    let kind = match ext.as_str() {
        "jcl" => "jcl_job",
        "cbl" | "cob" | "cobol" | "sqb" | "cpy" => "program",
        _ => return None,
    };
    Some((name, kind.to_string()))
}

fn resolve_user(
    store: &EstateSnapshot,
    from_id: &str,
    source_file: &str,
    acceptable: &[&str],
) -> Option<(String, String)> {
    if let Some(ent) = store.entities.get(from_id) {
        if acceptable.contains(&ent.kind.as_str()) {
            return Some((ent.name.clone(), ent.kind.clone()));
        }
        if ent.kind == "jcl_step" && acceptable.contains(&"jcl_job") {
            if let Some(job) = parent_job_for_step(store, ent) {
                return Some((job.name, job.kind));
            }
        }
    }
    infer_user_from_source(source_file).filter(|(_, kind)| acceptable.contains(&kind.as_str()))
}

fn indexed_files<'a>(index: &'a IndexResult, extensions: &[&str]) -> Vec<&'a FileEntry> {
    let mut out = Vec::new();
    for ext in extensions {
        if let Some(files) = index.by_extension.get(*ext) {
            out.extend(files.iter());
        }
    }
    out
}

fn copybook_reference_lines(content: &str, copybook_name: &str) -> Vec<usize> {
    let target = copybook_name.to_uppercase();
    let mut lines = Vec::new();
    for (idx, line) in content.lines().enumerate() {
        for cap in COPY_REF.captures_iter(line) {
            let referenced = cap[1].trim_end_matches('.').to_uppercase();
            if referenced == target {
                lines.push(idx + 1);
                break;
            }
        }
    }
    lines
}

fn procedure_reference_lines(content: &str, proc_name: &str) -> Vec<usize> {
    let target = proc_name.to_uppercase();
    let mut lines = Vec::new();
    for (idx, line) in content.lines().enumerate() {
        let upper = line.to_uppercase();
        if !upper.contains("EXEC") {
            continue;
        }

        let mut matched = false;
        if let Some(cap) = JCL_PROC_EQ.captures(line) {
            if cap[1].to_uppercase() == target {
                lines.push(idx + 1);
                matched = true;
            }
        }
        if matched || upper.contains("PGM=") {
            continue;
        }
        if let Some(cap) = JCL_EXEC_POS.captures(line) {
            if cap[1].to_uppercase() == target {
                lines.push(idx + 1);
            }
        }
    }
    lines
}

fn user_kind_for_extension(ext: &str) -> &'static str {
    match ext {
        "jcl" => "jcl_job",
        _ => "program",
    }
}

fn scan_index_for_copybook(
    index: &IndexResult,
    root: &Path,
    copybook_path: &str,
    copybook_name: &str,
) -> Vec<UsedByEntry> {
    let mut entries = Vec::new();
    let target_path = copybook_path.replace('\\', "/");

    for file in indexed_files(index, COBOL_SCAN_EXTS) {
        if file.relative_path.replace('\\', "/") == target_path {
            continue;
        }

        let full_path = root.join(&file.relative_path);
        let Ok(content) = std::fs::read_to_string(&full_path) else {
            continue;
        };

        let hits = copybook_reference_lines(&content, copybook_name);
        if hits.is_empty() {
            continue;
        }

        entries.push(UsedByEntry {
            name: file_stem_upper(&file.relative_path),
            kind: user_kind_for_extension(&file.extension).to_string(),
            path: Some(file.relative_path.replace('\\', "/")),
            rel_type: "COPY".to_string(),
            line: hits.first().copied(),
        });
    }

    entries
}

fn scan_index_for_procedure(
    index: &IndexResult,
    root: &Path,
    procedure_path: &str,
    procedure_name: &str,
) -> Vec<UsedByEntry> {
    let mut entries = Vec::new();
    let target_path = procedure_path.replace('\\', "/");

    for file in indexed_files(index, JCL_SCAN_EXTS) {
        if file.relative_path.replace('\\', "/") == target_path {
            continue;
        }

        let full_path = root.join(&file.relative_path);
        let Ok(content) = std::fs::read_to_string(&full_path) else {
            continue;
        };

        let hits = procedure_reference_lines(&content, procedure_name);
        if hits.is_empty() {
            continue;
        }

        entries.push(UsedByEntry {
            name: file.name.trim_end_matches(&format!(".{}", file.extension)).to_uppercase(),
            kind: "jcl_job".to_string(),
            path: Some(file.relative_path.replace('\\', "/")),
            rel_type: "EXEC PROC".to_string(),
            line: hits.first().copied(),
        });
    }

    entries
}

fn collect_file_used_by_from_estate(
    store: &EstateSnapshot,
    root: &Path,
    file_path: &str,
    ext: &str,
) -> Vec<UsedByEntry> {
    let entity_kind = match entity_kind_for_extension(ext) {
        Some(k) => k,
        None => return Vec::new(),
    };
    let name = file_stem_upper(file_path);
    let Some(eid) = resolve_entity_id(store, entity_kind, &name) else {
        return Vec::new();
    };

    let acceptable = acceptable_user_kinds(entity_kind);
    let mut entries = Vec::new();

    for edge in dependents_of(store, &eid) {
        let Some((user_name, user_kind)) =
            resolve_user(store, &edge.from_id, &edge.source_file, acceptable)
        else {
            continue;
        };

        let path = path_from_source_file(root, &edge.source_file).or_else(|| {
            store
                .entities
                .get(&edge.from_id)
                .and_then(|e| e.source_files.first())
                .and_then(|sf| path_from_source_file(root, sf))
        });

        entries.push(UsedByEntry {
            name: user_name,
            kind: user_kind,
            path,
            rel_type: edge.rel_type.clone(),
            line: edge.line,
        });
    }

    entries
}

fn merge_used_by(mut entries: Vec<UsedByEntry>) -> Vec<UsedByEntry> {
    let mut seen = HashSet::new();
    entries.retain(|entry| {
        let key = format!(
            "{}:{}:{}",
            entry.kind,
            entry.name,
            entry.path.as_deref().unwrap_or("")
        );
        seen.insert(key)
    });
    entries.sort_by(|a, b| a.name.cmp(&b.name).then(a.kind.cmp(&b.kind)));
    entries
}

/// Programs that COPY a copybook, or JCL jobs that EXEC a procedure.
/// Scans indexed source files across the codebase and merges estate graph hits when available.
pub fn collect_file_used_by(
    store: Option<&EstateSnapshot>,
    index: Option<&IndexResult>,
    root: &Path,
    file_path: &str,
    ext: &str,
) -> Vec<UsedByEntry> {
    let entity_kind = match entity_kind_for_extension(ext) {
        Some(k) => k,
        None => return Vec::new(),
    };
    let name = file_stem_upper(file_path);
    let mut entries = Vec::new();

    if let Some(index) = index {
        let scanned = match entity_kind {
            "copybook" => scan_index_for_copybook(index, root, file_path, &name),
            "jcl_proc" => scan_index_for_procedure(index, root, file_path, &name),
            _ => Vec::new(),
        };
        entries.extend(scanned);
    }

    if let Some(store) = store {
        entries.extend(collect_file_used_by_from_estate(
            store, root, file_path, ext,
        ));
    }

    merge_used_by(entries)
}

pub fn used_by_to_json(entries: &[UsedByEntry]) -> Vec<Value> {
    entries
        .iter()
        .map(|e| {
            json!({
                "name": e.name,
                "kind": e.kind,
                "path": e.path,
                "rel_type": e.rel_type,
                "line": e.line,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DependencyEdge, EstateEntity, FileEntry};

    fn sample_store() -> EstateSnapshot {
        let mut store = EstateSnapshot::empty(Path::new("/repo"));
        let copybook_id = entity_id("copybook", "ACCTREC");
        let program_id = entity_id("program", "PAYMENT");
        let proc_id = entity_id("jcl_proc", "MYPROC");
        let job_id = entity_id("jcl_job", "TESTJOB2");
        let step_id = entity_id("jcl_step", "RUN1");

        store.entities.insert(
            copybook_id.clone(),
            EstateEntity {
                id: copybook_id.clone(),
                kind: "copybook".to_string(),
                name: "ACCTREC".to_string(),
                properties: Default::default(),
                source_files: vec!["/repo/copybooks/ACCTREC.cpy".into()],
                line_count: 0,
            },
        );
        store.entities.insert(
            program_id.clone(),
            EstateEntity {
                id: program_id,
                kind: "program".to_string(),
                name: "PAYMENT".to_string(),
                properties: Default::default(),
                source_files: vec!["/repo/cbl/PAYMENT.cbl".into()],
                line_count: 0,
            },
        );
        store.entities.insert(
            proc_id.clone(),
            EstateEntity {
                id: proc_id.clone(),
                kind: "jcl_proc".to_string(),
                name: "MYPROC".to_string(),
                properties: Default::default(),
                source_files: vec!["/repo/procs/MYPROC.prc".into()],
                line_count: 0,
            },
        );
        store.entities.insert(
            job_id.clone(),
            EstateEntity {
                id: job_id.clone(),
                kind: "jcl_job".to_string(),
                name: "TESTJOB2".to_string(),
                properties: Default::default(),
                source_files: vec!["/repo/jcl/TESTJOB2.jcl".into()],
                line_count: 0,
            },
        );
        store.entities.insert(
            step_id.clone(),
            EstateEntity {
                id: step_id.clone(),
                kind: "jcl_step".to_string(),
                name: "RUN1".to_string(),
                properties: Default::default(),
                source_files: vec!["/repo/jcl/TESTJOB2.jcl".into()],
                line_count: 0,
            },
        );

        store.edges.push(DependencyEdge {
            from_id: entity_id("program", "PAYMENT"),
            to_id: copybook_id,
            rel_type: "USES_COPYBOOK".to_string(),
            source_file: "/repo/cbl/PAYMENT.cbl".to_string(),
            line: Some(42),
            properties: Default::default(),
            user_asserted: false,
        });
        store.edges.push(DependencyEdge {
            from_id: job_id.clone(),
            to_id: step_id.clone(),
            rel_type: "CONTAINS".to_string(),
            source_file: "/repo/jcl/TESTJOB2.jcl".to_string(),
            line: None,
            properties: Default::default(),
            user_asserted: false,
        });
        store.edges.push(DependencyEdge {
            from_id: step_id,
            to_id: proc_id,
            rel_type: "INVOKES".to_string(),
            source_file: "/repo/jcl/TESTJOB2.jcl".to_string(),
            line: Some(2),
            properties: Default::default(),
            user_asserted: false,
        });

        store
    }

    fn sample_index(root: &str) -> IndexResult {
        IndexResult {
            root: root.to_string(),
            files: vec![
                FileEntry {
                    name: "PAYMENT.cbl".into(),
                    relative_path: "cbl/PAYMENT.cbl".into(),
                    extension: "cbl".into(),
                    size_bytes: 1,
                    modified_ts: 0.0,
                },
                FileEntry {
                    name: "ACCTREC.cpy".into(),
                    relative_path: "copybooks/ACCTREC.cpy".into(),
                    extension: "cpy".into(),
                    size_bytes: 1,
                    modified_ts: 0.0,
                },
                FileEntry {
                    name: "TESTJOB2.jcl".into(),
                    relative_path: "jcl/TESTJOB2.jcl".into(),
                    extension: "jcl".into(),
                    size_bytes: 1,
                    modified_ts: 0.0,
                },
                FileEntry {
                    name: "MYPROC.prc".into(),
                    relative_path: "procs/MYPROC.prc".into(),
                    extension: "prc".into(),
                    size_bytes: 1,
                    modified_ts: 0.0,
                },
            ],
            by_extension: {
                let mut map = std::collections::HashMap::new();
                map.insert(
                    "cbl".into(),
                    vec![FileEntry {
                        name: "PAYMENT.cbl".into(),
                        relative_path: "cbl/PAYMENT.cbl".into(),
                        extension: "cbl".into(),
                        size_bytes: 1,
                        modified_ts: 0.0,
                    }],
                );
                map.insert(
                    "cpy".into(),
                    vec![FileEntry {
                        name: "ACCTREC.cpy".into(),
                        relative_path: "copybooks/ACCTREC.cpy".into(),
                        extension: "cpy".into(),
                        size_bytes: 1,
                        modified_ts: 0.0,
                    }],
                );
                map.insert(
                    "jcl".into(),
                    vec![FileEntry {
                        name: "TESTJOB2.jcl".into(),
                        relative_path: "jcl/TESTJOB2.jcl".into(),
                        extension: "jcl".into(),
                        size_bytes: 1,
                        modified_ts: 0.0,
                    }],
                );
                map.insert(
                    "prc".into(),
                    vec![FileEntry {
                        name: "MYPROC.prc".into(),
                        relative_path: "procs/MYPROC.prc".into(),
                        extension: "prc".into(),
                        size_bytes: 1,
                        modified_ts: 0.0,
                    }],
                );
                map
            },
            scan_seconds: 0.0,
            skipped_dirs: 0,
        }
    }

    #[test]
    fn copybook_used_by_programs_from_estate() {
        let store = sample_store();
        let users = collect_file_used_by(
            Some(&store),
            None,
            Path::new("/repo"),
            "copybooks/ACCTREC.cpy",
            "cpy",
        );
        assert_eq!(users.len(), 1);
        assert_eq!(users[0].name, "PAYMENT");
        assert_eq!(users[0].kind, "program");
        assert_eq!(users[0].path.as_deref(), Some("cbl/PAYMENT.cbl"));
    }

    #[test]
    fn procedure_used_by_jcl_jobs_from_estate() {
        let store = sample_store();
        let users = collect_file_used_by(
            Some(&store),
            None,
            Path::new("/repo"),
            "procs/MYPROC.prc",
            "prc",
        );
        assert_eq!(users.len(), 1);
        assert_eq!(users[0].name, "TESTJOB2");
        assert_eq!(users[0].kind, "jcl_job");
        assert_eq!(users[0].path.as_deref(), Some("jcl/TESTJOB2.jcl"));
    }

    #[test]
    fn copybook_used_by_programs_from_index_scan_without_estate() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("cbl")).unwrap();
        std::fs::create_dir_all(root.join("copybooks")).unwrap();
        std::fs::write(
            root.join("cbl/PAYMENT.cbl"),
            "       IDENTIFICATION DIVISION.\n       COPY ACCTREC.\n",
        )
        .unwrap();
        std::fs::write(root.join("copybooks/ACCTREC.cpy"), "       01 ACCT-REC.\n").unwrap();

        let index = sample_index(&root.to_string_lossy());
        let users = collect_file_used_by(
            None,
            Some(&index),
            root,
            "copybooks/ACCTREC.cpy",
            "cpy",
        );
        assert_eq!(users.len(), 1);
        assert_eq!(users[0].name, "PAYMENT");
        assert_eq!(users[0].rel_type, "COPY");
        assert_eq!(users[0].line, Some(2));
    }

    #[test]
    fn procedure_used_by_jcl_jobs_from_index_scan_without_estate() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("jcl")).unwrap();
        std::fs::create_dir_all(root.join("procs")).unwrap();
        std::fs::write(
            root.join("jcl/TESTJOB2.jcl"),
            "//TESTJOB2 JOB (ACCT),'TEST',CLASS=A\n//RUN1    EXEC PROC=MYPROC\n",
        )
        .unwrap();
        std::fs::write(
            root.join("procs/MYPROC.prc"),
            "//MYPROC  PROC\n//STEP1   EXEC PGM=IEFBR14\n",
        )
        .unwrap();

        let index = sample_index(&root.to_string_lossy());
        let users = collect_file_used_by(
            None,
            Some(&index),
            root,
            "procs/MYPROC.prc",
            "prc",
        );
        assert_eq!(users.len(), 1);
        assert_eq!(users[0].name, "TESTJOB2");
        assert_eq!(users[0].rel_type, "EXEC PROC");
        assert_eq!(users[0].line, Some(2));
    }
}
