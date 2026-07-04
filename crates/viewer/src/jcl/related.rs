//! Related-file resolution and source panels for JCL viewer (Python `jcl_flow_viewer` parity).

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use reliq_jcl_engine::models::output::AnalysisResult;
use reliq_workspace::{FileEntry, IndexResult};
use serde_json::{Value, json};

pub fn find_proc_libraries(root: &Path) -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    for name in ["proc", "procs", "prc"] {
        find_dirs_named(root, name, &mut candidates);
    }
    candidates.truncate(20);
    candidates
}

pub fn find_include_libraries(root: &Path) -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    for name in ["include", "includes", "inc", "jcl", "parmlib"] {
        find_dirs_named(root, name, &mut candidates);
    }
    candidates.truncate(20);
    candidates
}

fn find_dirs_named(root: &Path, target: &str, out: &mut Vec<PathBuf>) {
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if name.eq_ignore_ascii_case(target) {
                    out.push(path.clone());
                }
                if !name.starts_with('.') && name != "node_modules" && name != "target" {
                    stack.push(path);
                }
            }
        }
    }
}

fn find_indexed_file(index: &IndexResult, stem: &str, extensions: &[&str]) -> Option<FileEntry> {
    let stem_up = stem.to_uppercase();
    for ext in extensions {
        if let Some(entries) = index.by_extension.get(*ext) {
            for entry in entries {
                let name_stem = Path::new(&entry.name)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or(&entry.name)
                    .to_uppercase();
                if name_stem == stem_up {
                    return Some(entry.clone());
                }
            }
        }
    }
    None
}

fn member_from_dsn(dsn: Option<&str>) -> Option<String> {
    let dsn = dsn?;
    let upper = dsn.to_uppercase();
    if let Some(start) = upper.find('(')
        && let Some(end) = upper.find(')') {
            let member = &upper[start + 1..end];
            if !member.is_empty() {
                return Some(member.to_string());
            }
        }
    None
}

fn add_related(related: &mut HashMap<String, Value>, entry: &FileEntry, role: &str, node_id: &str) {
    let key = entry.relative_path.replace('\\', "/");
    if let Some(existing) = related.get_mut(&key) {
        if let Some(ids) = existing.get_mut("node_ids").and_then(|v| v.as_array_mut())
            && !ids.iter().any(|v| v.as_str() == Some(node_id)) {
                ids.push(json!(node_id));
            }
        return;
    }
    related.insert(
        key,
        json!({
            "name": entry.name,
            "relative_path": entry.relative_path,
            "extension": entry.extension,
            "role": role,
            "node_ids": [node_id],
        }),
    );
}

/// Map logical JCL references to openable workspace files.
pub fn resolve_related_files(
    result: &AnalysisResult,
    index: Option<&IndexResult>,
    root: Option<&Path>,
) -> HashMap<String, Value> {
    let mut related = HashMap::new();
    let Some(index) = index else {
        return related;
    };

    for job in &result.jobs {
        for step in &job.steps {
            let mut ims_prog: Option<String> = None;
            for summary in &result.summaries {
                if summary.job != job.name {
                    continue;
                }
                for ss in &summary.steps {
                    if ss.step == step.name {
                        if let Some(ref prog) = ss.program {
                            let exec_pgm = step.exec_node.pgm.as_deref().unwrap_or("");
                            if prog != exec_pgm {
                                ims_prog = Some(prog.clone());
                            }
                        }
                        if let Some(ref psb) = ss.psb
                            && let Some(entry) = find_indexed_file(index, psb, &["psb"]) {
                                add_related(
                                    &mut related,
                                    &entry,
                                    "PSB",
                                    &format!("PSB:{}", psb.to_uppercase()),
                                );
                            }
                    }
                }
            }

            let prog = ims_prog
                .or_else(|| step.exec_node.pgm.clone())
                .filter(|p| !p.is_empty());
            if let Some(ref pgm) = prog
                && let Some(entry) =
                    find_indexed_file(index, pgm, &["cbl", "cob", "cobol", "sqb", "asm"])
                {
                    add_related(
                        &mut related,
                        &entry,
                        "Program",
                        &format!("Program:{}", pgm.to_uppercase()),
                    );
                }

            let proc = step
                .original_proc
                .as_deref()
                .or(step.exec_node.proc.as_deref())
                .filter(|p| !p.is_empty());
            if let Some(proc_name) = proc {
                let mut entry = find_indexed_file(index, proc_name, &["prc", "proc"]);
                if entry.is_none()
                    && let Some(root) = root {
                        for pp in find_proc_libraries(root) {
                            if let Ok(read) = std::fs::read_dir(&pp) {
                                for fp in read.flatten() {
                                    let path = fp.path();
                                    if path.is_file()
                                        && path
                                            .file_stem()
                                            .and_then(|s| s.to_str())
                                            .is_some_and(|s| s.eq_ignore_ascii_case(proc_name))
                                    {
                                        let rel = path
                                            .strip_prefix(&index.root)
                                            .unwrap_or(&path)
                                            .to_string_lossy()
                                            .replace('\\', "/");
                                        entry = Some(FileEntry {
                                            name: path
                                                .file_name()
                                                .and_then(|n| n.to_str())
                                                .unwrap_or("")
                                                .to_string(),
                                            relative_path: rel,
                                            extension: path
                                                .extension()
                                                .and_then(|e| e.to_str())
                                                .unwrap_or("")
                                                .to_lowercase(),
                                            size_bytes: path
                                                .metadata()
                                                .map(|m| m.len())
                                                .unwrap_or(0),
                                            modified_ts: path
                                                .metadata()
                                                .and_then(|m| m.modified())
                                                .map(|t| {
                                                    t.duration_since(std::time::UNIX_EPOCH)
                                                        .map(|d| d.as_secs_f64())
                                                        .unwrap_or(0.0)
                                                })
                                                .unwrap_or(0.0),
                                        });
                                        break;
                                    }
                                }
                            }
                            if entry.is_some() {
                                break;
                            }
                        }
                    }
                if let Some(entry) = entry {
                    add_related(
                        &mut related,
                        &entry,
                        "PROC",
                        &format!("PROC:{}", proc_name.to_uppercase()),
                    );
                }
            }

            for dd in &step.exec_node.dds {
                if let Some(ref dsn) = dd.dsn {
                    if dsn.to_uppercase().contains("CPY")
                        && let Some(member) = member_from_dsn(Some(dsn))
                            && let Some(entry) = find_indexed_file(index, &member, &["cpy"]) {
                                add_related(
                                    &mut related,
                                    &entry,
                                    "Copybook",
                                    &format!("Dataset:{}", dsn.to_uppercase()),
                                );
                            }
                    if let Some(member) = member_from_dsn(Some(dsn))
                        && dsn.to_uppercase().contains(".CBL(")
                            && let Some(entry) =
                                find_indexed_file(index, &member, &["cbl", "cob", "sqb"])
                            {
                                add_related(
                                    &mut related,
                                    &entry,
                                    "Source",
                                    &format!("Dataset:{}", dsn.to_uppercase()),
                                );
                            }
                }
            }
        }
    }
    related
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Build per-related-file source panels for the JCL viewer sidebar.
pub fn build_file_panels(file_meta: &HashMap<String, Value>, _primary_path: &Path) -> Value {
    let mut panels = serde_json::Map::new();
    for (key, meta) in file_meta {
        let full = meta
            .get("full_path")
            .and_then(|v| v.as_str())
            .map(PathBuf::from);
        let Some(full) = full.filter(|p| p.is_file()) else {
            continue;
        };
        let content = std::fs::read_to_string(&full).unwrap_or_default();
        let lines: Vec<&str> = content.lines().collect();
        let mut rows = String::new();
        for (i, line) in lines.iter().enumerate() {
            let lineno = i + 1;
            let inner = escape_html(line);
            rows.push_str(&format!(
                r#"<tr data-line="{lineno}" id="line-{lineno}"><td class="ln">{lineno}</td><td class="src-line"><pre>{inner}</pre></td></tr>"#
            ));
        }
        panels.insert(
            key.clone(),
            json!({
                "name": meta.get("name").cloned().unwrap_or(json!("")),
                "role": meta.get("role").cloned().unwrap_or(json!("")),
                "html": rows,
                "totalLines": lines.len(),
                "source": content,
            }),
        );
    }
    Value::Object(panels)
}

pub fn enrich_file_meta(
    related: &HashMap<String, Value>,
    index: Option<&IndexResult>,
    fallback_parent: &Path,
) -> HashMap<String, Value> {
    let mut file_meta = HashMap::new();
    for (rel_path, info) in related {
        let full = if let Some(index) = index {
            Path::new(&index.root).join(rel_path)
        } else {
            fallback_parent.join(rel_path)
        };
        if full.is_file() {
            let mut meta = info.clone();
            if let Some(obj) = meta.as_object_mut() {
                obj.insert(
                    "full_path".into(),
                    json!(full.canonicalize().unwrap_or(full).to_string_lossy()),
                );
                if let Some(ext) = info.get("extension").and_then(|v| v.as_str()) {
                    obj.insert("extension".into(), json!(ext));
                }
            }
            file_meta.insert(rel_path.clone(), meta);
        }
    }
    file_meta
}
