use reliq_document_processing::{normalize, parse_frontmatter};
use reliq_knowledge::{Document, Provenance, SourceType};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::adapter::{DocumentAdapter, SyncResult};

/// Helper to compute checksum of content
fn compute_checksum(content: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(content.as_bytes());
    let result = hasher.finalize();
    result.iter().map(|b| format!("{:02x}", b)).collect()
}

pub struct LocalFilesAdapter {
    pub workspace_root: PathBuf,
    pub target_dir: PathBuf,
    pub allowed_extensions: Vec<String>,
}

impl LocalFilesAdapter {
    pub fn new(workspace_root: PathBuf, target_dir: PathBuf) -> Self {
        Self {
            workspace_root,
            target_dir,
            allowed_extensions: vec![
                "md".to_string(),
                "txt".to_string(),
                "rst".to_string(),
                "adoc".to_string(),
                "json".to_string(),
            ],
        }
    }

    fn file_to_source_type(&self, ext: &str) -> SourceType {
        match ext {
            "md" => SourceType::Markdown,
            "txt" => SourceType::Text,
            "json" => SourceType::Text,
            _ => SourceType::Text,
        }
    }
}

impl DocumentAdapter for LocalFilesAdapter {
    fn name(&self) -> &str {
        "local_files"
    }

    async fn authenticate(&self) -> anyhow::Result<()> {
        if !self.target_dir.exists() {
            return Err(anyhow::anyhow!(
                "Target directory does not exist: {:?}",
                self.target_dir
            ));
        }
        Ok(())
    }

    async fn discover_documents(&self) -> anyhow::Result<Vec<String>> {
        let mut files = Vec::new();
        for entry in WalkDir::new(&self.target_dir)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if entry.file_type().is_file() {
                let path = entry.path();
                if let Some(ext) = path.extension().and_then(|e| e.to_str())
                    && self.allowed_extensions.contains(&ext.to_lowercase())
                {
                    files.push(path.to_string_lossy().to_string());
                }
            }
        }
        Ok(files)
    }

    async fn fetch_document(&self, id: &str) -> anyhow::Result<Document> {
        let path = Path::new(id);
        let raw_content = fs::read_to_string(path)?;
        let checksum = compute_checksum(&raw_content);

        let relative_path = path
            .strip_prefix(&self.workspace_root)
            .unwrap_or(path)
            .to_string_lossy()
            .to_string();

        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or_default()
            .to_lowercase();

        let source_type = self.file_to_source_type(&ext);
        let title = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Untitled")
            .to_string();

        let provenance = Provenance::new_system(
            "local_files_adapter",
            "local_fs",
            &relative_path,
            &checksum,
            "fs_ingestion",
        );

        let (metadata, cleaned_body) = parse_frontmatter(&raw_content);
        let normalized = normalize(&cleaned_body);

        let mut doc = Document::new(
            source_type,
            title,
            raw_content,
            format!("text/{}", ext),
            provenance,
        );
        doc.normalized_content = normalized;
        doc.metadata = metadata;

        Ok(doc)
    }

    async fn sync(&self) -> anyhow::Result<SyncResult> {
        let mut result = SyncResult::new();
        let files = self.discover_documents().await?;

        for file_path in files {
            result.processed_count += 1;
            match self.fetch_document(&file_path).await {
                Ok(_) => {
                    result.created_count += 1; // Simplification: assume all are created for mock sync
                }
                Err(err) => {
                    result
                        .errors
                        .push(format!("Failed to sync {file_path}: {err}"));
                }
            }
        }

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::Write;

    #[tokio::test]
    async fn test_local_files_adapter() {
        let temp_dir = std::env::temp_dir().join("reliq_test_dir");
        fs::create_dir_all(&temp_dir).unwrap();

        let file_path = temp_dir.join("test_doc.md");
        {
            let mut file = File::create(&file_path).unwrap();
            writeln!(file, "---").unwrap();
            writeln!(file, "title: ATM Document").unwrap();
            writeln!(file, "language: en").unwrap();
            writeln!(file, "---").unwrap();
            writeln!(file, "This is the body of the ATM document.").unwrap();
        }

        let adapter = LocalFilesAdapter::new(temp_dir.clone(), temp_dir.clone());
        adapter.authenticate().await.unwrap();

        let docs = adapter.discover_documents().await.unwrap();
        assert!(!docs.is_empty());
        assert!(docs.iter().any(|d| d.contains("test_doc.md")));

        let doc = adapter
            .fetch_document(&file_path.to_string_lossy())
            .await
            .unwrap();
        assert_eq!(doc.title, "test_doc");
        assert_eq!(doc.metadata["title"], "ATM Document");
        assert_eq!(
            doc.normalized_content.trim(),
            "This is the body of the ATM document."
        );

        fs::remove_file(&file_path).unwrap();
        fs::remove_dir(&temp_dir).unwrap();
    }
}
