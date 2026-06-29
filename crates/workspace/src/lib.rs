//! Workspace management module for RELIQ.

mod error;
mod service;

pub use error::WorkspaceError;
pub use service::{WorkspaceService, FileEntry, IndexResult};

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterResponse {
    pub project_id: String,
    pub name: String,
    pub root_path: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtensionStat {
    pub ext: String,
    pub label: String,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceResponse {
    pub project_id: String,
    pub root_path: String,
    pub file_count: usize,
    pub extension_count: usize,
    pub scan_seconds: f64,
    pub extensions: Vec<ExtensionStat>,
    pub cache: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeFile {
    pub name: String,
    pub path: String,
    pub size_bytes: u64,
    pub modified_ts: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeGroup {
    pub ext: String,
    pub label: String,
    pub files: Vec<TreeFile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeResponse {
    pub groups: Vec<TreeGroup>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileResponse {
    pub path: String,
    pub name: String,
    pub extension: String,
    pub label: String,
    pub content: String,
    pub encoding: String,
    pub size_bytes: u64,
    pub line_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveFileResponse {
    pub path: String,
    pub saved: bool,
    pub line_count: usize,
}

/// Creates a new workspace service instance.
pub fn create_service() -> WorkspaceService {
    WorkspaceService::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_workspace_lifecycle() {
        let temp_dir = std::env::temp_dir().join(format!("reliq_test_{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&temp_dir).unwrap();

        let file1 = temp_dir.join("test.cbl");
        fs::write(&file1, "       IDENTIFICATION DIVISION.\r\n       PROGRAM-ID. HELLO.\r\n").unwrap();

        let file2 = temp_dir.join("ignored.txt");
        fs::write(&file2, "some dummy text").unwrap();

        let service = create_service();

        // 1. Register project
        let reg = service.register_project(temp_dir.clone(), "TestProject".to_string()).unwrap();
        assert_eq!(reg.name, "TestProject");
        assert_eq!(reg.status, "active");

        // 2. Get workspace status
        let ws = service.get_workspace(&reg.project_id).unwrap();
        assert_eq!(ws.project_id, reg.project_id);
        assert!(ws.file_count >= 2);

        // Check extensions sorting and label
        assert!(!ws.extensions.is_empty());
        assert_eq!(ws.extensions[0].ext, "cbl");
        assert_eq!(ws.extensions[0].label, "COBOL Module (.cbl)");

        // 3. Get file tree
        let tree = service.get_tree(&reg.project_id, None).unwrap();
        assert!(tree.groups.iter().any(|g| g.ext == "cbl"));

        // 4. Read file content
        let file_resp = service.get_file(&reg.project_id, "test.cbl").unwrap();
        assert_eq!(file_resp.name, "test.cbl");
        assert_eq!(file_resp.content, "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. HELLO.\n");
        assert_eq!(file_resp.line_count, 3);

        // 5. Save file changes
        let save_resp = service.save_file(&reg.project_id, "test.cbl", "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. HELLO-NEW.\n").unwrap();
        assert!(save_resp.saved);

        // 6. Verify changed content
        let file_resp_updated = service.get_file(&reg.project_id, "test.cbl").unwrap();
        assert_eq!(file_resp_updated.content, "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. HELLO-NEW.\n");

        // Clean up temp dir
        let _ = fs::remove_dir_all(&temp_dir);
    }
}
