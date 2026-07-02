//! User-writable app data under `Documents/.reliq` (kept outside the repo / Tauri watch tree).

use std::path::{Path, PathBuf};

/// `~/Documents/.reliq` (or platform equivalent).
pub fn reliq_documents_dir() -> PathBuf {
    let base = dirs::document_dir().unwrap_or_else(|| {
        std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
    });
    base.join(".reliq")
}

/// Global project registry (`api_projects.json`).
pub fn registry_path() -> PathBuf {
    reliq_documents_dir().join("api_projects.json")
}

/// Default TN3270 / sample COBOL workspace (not under `src-tauri`).
pub fn default_mainframe_workspace() -> PathBuf {
    reliq_documents_dir().join("workspaces").join("mainframe")
}

/// Per-project cache/index directory keyed by stable project id from root path.
pub fn project_data_dir(root: &Path) -> PathBuf {
    let canonical = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let id = uuid::Uuid::new_v5(
        &uuid::Uuid::NAMESPACE_URL,
        canonical.to_string_lossy().as_bytes(),
    );
    reliq_documents_dir().join("projects").join(id.to_string())
}

/// Map legacy in-repo paths to the Documents workspace.
pub fn normalize_register_path(path: PathBuf) -> PathBuf {
    let lossy = path.to_string_lossy();
    if lossy == "./mainframe_workspace"
        || lossy == "mainframe_workspace"
        || lossy.ends_with("/mainframe_workspace")
        || lossy.ends_with("\\mainframe_workspace")
    {
        return default_mainframe_workspace();
    }
    path
}

pub fn ensure_dir(path: &Path) -> std::io::Result<()> {
    if !path.exists() {
        std::fs::create_dir_all(path)?;
    }
    Ok(())
}
