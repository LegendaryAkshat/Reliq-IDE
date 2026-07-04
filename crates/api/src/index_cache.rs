//! SQLite-backed index load/save — mirrors Python `ensure_indexed` + `reindex`.

use reliq_cache_db::CacheDb;
use reliq_config::hardware_limits;
use reliq_workspace::{
    IndexResult, WorkspaceError, WorkspaceService, index_codebase, invalidate_project_estate,
    project_ignore_dirs, set_project_index,
};
use serde_json::{Value, json};

pub fn ensure_index_cached(
    service: &WorkspaceService,
    project_id: &str,
) -> Result<IndexResult, WorkspaceError> {
    if let Ok(index) = service.ensure_index(project_id) {
        return Ok(index);
    }

    let root = service.resolve_project(project_id)?;
    let ignore = project_ignore_dirs(project_id);
    let ignore_opt = if ignore.is_empty() {
        None
    } else {
        Some(ignore.as_slice())
    };

    let db = CacheDb::new(&root);
    if let Some(cached) = db.load_index(ignore_opt) {
        let limits = hardware_limits();
        let valid = if db.index_fingerprint_matches(&cached, ignore_opt) {
            db.validate_index_fast(&cached, limits.index_validate_samples)
        } else {
            db.validate_index_fast(
                &cached,
                cached.files.len().min(limits.index_validate_max_checks),
            )
        };
        if valid {
            set_project_index(project_id, cached.clone(), ignore);
            return Ok(cached);
        }
    }

    let index = index_codebase(&root, ignore_opt)?;
    db.save_index(&index, ignore_opt);
    set_project_index(project_id, index.clone(), ignore);
    Ok(index)
}

pub fn handle_reindex(
    service: &WorkspaceService,
    project_id: &str,
    extra_ignore: Option<Vec<String>>,
) -> Result<Value, String> {
    let ignore = extra_ignore.unwrap_or_else(|| project_ignore_dirs(project_id));
    let ignore_opt = if ignore.is_empty() {
        None
    } else {
        Some(ignore.as_slice())
    };

    let index = service
        .reindex(project_id, Some(ignore.clone()))
        .map_err(|e| e.to_string())?;
    let root = service
        .resolve_project(project_id)
        .map_err(|e| e.to_string())?;
    CacheDb::new(&root).save_index(&index, ignore_opt);
    set_project_index(project_id, index.clone(), ignore);
    invalidate_project_estate(project_id);

    Ok(json!({
        "project_id": project_id,
        "file_count": index.files.len(),
        "scan_seconds": index.scan_seconds,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use reliq_workspace::IndexResult;

    #[test]
    fn index_cache_load_save_validate() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("hello.cbl");
        std::fs::write(&file, "       IDENTIFICATION DIVISION.").unwrap();

        let meta = std::fs::metadata(&file).unwrap();
        let mtime = meta
            .modified()
            .unwrap()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs_f64();

        let entry = reliq_workspace::FileEntry {
            name: "hello.cbl".into(),
            relative_path: "hello.cbl".into(),
            extension: "cbl".into(),
            size_bytes: meta.len(),
            modified_ts: mtime,
        };
        let mut by_ext = std::collections::HashMap::new();
        by_ext.insert("cbl".into(), vec![entry.clone()]);
        let index = IndexResult {
            root: dir.path().to_string_lossy().into_owned(),
            files: vec![entry],
            by_extension: by_ext,
            scan_seconds: 0.01,
            skipped_dirs: 0,
        };

        let db = CacheDb::new(dir.path());
        db.save_index(&index, None);
        let loaded = db.load_index(None).expect("loaded index");
        assert_eq!(loaded.files.len(), 1);
        assert!(db.validate_index(&loaded));
    }
}
