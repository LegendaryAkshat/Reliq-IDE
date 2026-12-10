//! Workspace management module for RELIQ.

mod entry_program;
mod error;
mod feedback;
mod file_preview;
mod lineage;
mod neo4j_export;
mod queries;
mod service;
mod store;
mod subgraph;
mod used_by;

pub use file_preview::{FilePreviewKind, classify_file_preview};

pub use entry_program::pick_entry_program;
pub use feedback::{apply_feedback, list_feedback, new_feedback};
pub use lineage::{dataset_lineage, emit_cross_job_lineage_edges, jobs_for_program, normalize_dsn};
pub use neo4j_export::export_estate_cypher_script;
pub use queries::EstateQueryEngine;
pub use store::{
    dependencies_of, dependents_of, entities_by_kind, entity_id, find_entity_by_name,
    resolve_entity,
};
pub use subgraph::{build_ranked_neighbors, build_subgraph};
pub use used_by::{UsedByEntry, collect_file_used_by, used_by_to_json};

pub use error::WorkspaceError;
pub use service::{
    FileEntry, IndexResult, WorkspaceService, index_codebase, invalidate_project_estate,
    project_ignore_dirs, set_project_index,
};

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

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
    #[serde(default = "default_preview_text")]
    pub preview: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_base64: Option<String>,
}

fn default_preview_text() -> String {
    "text".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveFileResponse {
    pub path: String,
    pub saved: bool,
    pub line_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EstateEntity {
    pub id: String,
    pub kind: String,
    pub name: String,
    pub properties: HashMap<String, serde_json::Value>,
    pub source_files: Vec<String>,
    pub line_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencyEdge {
    pub from_id: String,
    pub to_id: String,
    pub rel_type: String,
    pub source_file: String,
    pub line: Option<usize>,
    pub properties: HashMap<String, serde_json::Value>,
    pub user_asserted: bool,
}

impl DependencyEdge {
    pub fn new(from_id: &str, to_id: &str, rel_type: &str, path: &Path) -> Self {
        Self {
            from_id: from_id.to_string(),
            to_id: to_id.to_string(),
            rel_type: rel_type.to_string(),
            source_file: path.to_string_lossy().to_string(),
            line: None,
            properties: HashMap::new(),
            user_asserted: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdapterArtifacts {
    pub source_file: String,
    pub extension: String,
    pub engine: String,
    pub line_count: usize,
    pub byte_size: usize,
    pub entities: Vec<EstateEntity>,
    pub edges: Vec<DependencyEdge>,
    pub is_entry_point: bool,
    pub errors: Vec<String>,
    #[serde(default)]
    pub parse_warnings: Vec<String>,
}

impl AdapterArtifacts {
    pub fn new(path: &Path, engine: &str, line_count: usize) -> Self {
        let p = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        Self {
            source_file: p.to_string_lossy().to_string(),
            extension: p
                .extension()
                .map(|e| e.to_string_lossy().to_lowercase())
                .unwrap_or_default(),
            engine: engine.to_string(),
            line_count,
            byte_size: p.metadata().map(|m| m.len() as usize).unwrap_or(0),
            entities: Vec::new(),
            edges: Vec::new(),
            is_entry_point: false,
            errors: Vec::new(),
            parse_warnings: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileRecord {
    pub path: String,
    pub extension: String,
    pub engine: String,
    pub line_count: usize,
    pub byte_size: usize,
    pub is_entry_point: bool,
    pub analyzed: bool,
    pub errors: Vec<String>,
    #[serde(default)]
    pub parse_warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserFeedback {
    pub id: String,
    pub action: String,
    pub payload: HashMap<String, serde_json::Value>,
    pub created_at: String,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EstateSnapshot {
    pub root: String,
    pub entities: HashMap<String, EstateEntity>,
    pub edges: Vec<DependencyEdge>,
    pub files: HashMap<String, FileRecord>,
    pub feedback: Vec<UserFeedback>,
    pub stats: HashMap<String, serde_json::Value>,
    pub built_at: String,
    /// Outgoing edge indices keyed by entity id. Rebuilt via [`Self::rebuild_adjacency`].
    #[serde(skip)]
    pub adjacency_out: HashMap<String, Vec<usize>>,
    /// Incoming edge indices keyed by entity id. Rebuilt via [`Self::rebuild_adjacency`].
    #[serde(skip)]
    pub adjacency_in: HashMap<String, Vec<usize>>,
}

impl EstateSnapshot {
    pub fn empty(root: &Path) -> Self {
        Self {
            root: root.to_string_lossy().to_string(),
            entities: HashMap::new(),
            edges: Vec::new(),
            files: HashMap::new(),
            feedback: Vec::new(),
            stats: HashMap::new(),
            built_at: String::new(),
            adjacency_out: HashMap::new(),
            adjacency_in: HashMap::new(),
        }
    }

    /// Count graph edges whose target has no indexed definition.
    pub fn unresolved_dependency_count(&self) -> usize {
        self.edges
            .iter()
            .filter(|edge| {
                self.entities.get(&edge.to_id).is_none_or(|target| {
                    matches!(target.kind.as_str(), "program" | "copybook" | "procedure")
                        && target.source_files.is_empty()
                })
            })
            .count()
    }

    /// Rebuild `adjacency_out` / `adjacency_in` from `edges` for O(1) neighbor lookups.
    pub fn rebuild_adjacency(&mut self) {
        self.adjacency_out.clear();
        self.adjacency_in.clear();
        self.adjacency_out.reserve(self.edges.len());
        self.adjacency_in.reserve(self.edges.len());
        for (i, edge) in self.edges.iter().enumerate() {
            self.adjacency_out
                .entry(edge.from_id.clone())
                .or_default()
                .push(i);
            self.adjacency_in
                .entry(edge.to_id.clone())
                .or_default()
                .push(i);
        }
    }
}

/// Creates a new workspace service instance.
pub fn create_service() -> WorkspaceService {
    WorkspaceService::new()
}

/// Resolve repository root for legacy compatibility.
pub fn resolve_repo_root() -> String {
    let mut path = std::env::current_exe().unwrap_or_default();
    for _ in 0..8 {
        if path.join("api").join("server.py").exists() {
            return path.to_string_lossy().into_owned();
        }
        if path
            .join("AI_Code_Analyzer")
            .join("api")
            .join("server.py")
            .exists()
        {
            return path.join("AI_Code_Analyzer").to_string_lossy().into_owned();
        }
        if !path.pop() {
            break;
        }
    }
    "..".to_string()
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
        fs::write(
            &file1,
            "       IDENTIFICATION DIVISION.\r\n       PROGRAM-ID. HELLO.\r\n",
        )
        .unwrap();

        let file2 = temp_dir.join("ignored.txt");
        fs::write(&file2, "some dummy text").unwrap();

        let service = create_service();

        // 1. Register project
        let reg = service
            .register_project(temp_dir.clone(), "TestProject".to_string())
            .unwrap();
        assert_eq!(reg.name, "TestProject");
        assert_eq!(reg.status, "active");

        // The API populates the index before reading workspace status.
        let index = service.reindex(&reg.project_id, None).unwrap();
        set_project_index(&reg.project_id, index, Vec::new());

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
        assert_eq!(
            file_resp.content,
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. HELLO.\n"
        );
        assert_eq!(file_resp.line_count, 3);

        // 5. Save file changes
        let save_resp = service
            .save_file(
                &reg.project_id,
                "test.cbl",
                "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. HELLO-NEW.\n",
            )
            .unwrap();
        assert!(save_resp.saved);

        // 6. Verify changed content
        let file_resp_updated = service.get_file(&reg.project_id, "test.cbl").unwrap();
        assert_eq!(
            file_resp_updated.content,
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. HELLO-NEW.\n"
        );

        // Clean up temp dir
        let _ = fs::remove_dir_all(&temp_dir);
    }
}
