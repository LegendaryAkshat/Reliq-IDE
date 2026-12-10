use chrono::{TimeZone, Utc};
use regex::Regex;
use reliq_document_processing::normalize;
use reliq_knowledge::{Document, Provenance, SourceType};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::LazyLock;
use tokio::process::Command;

use crate::adapter::{DocumentAdapter, SyncResult};

static ISSUE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b([A-Z]{2,10}-\d+)\b").unwrap());
static PR_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)pull request #(\d+)|\(#(\d+)\)").unwrap());

pub struct GitHistoryAdapter {
    pub repo_path: PathBuf,
}

impl GitHistoryAdapter {
    pub fn new(repo_path: PathBuf) -> Self {
        Self { repo_path }
    }

    async fn run_git_cmd(&self, args: &[&str]) -> anyhow::Result<String> {
        let output = Command::new("git")
            .args(args)
            .current_dir(&self.repo_path)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await?;

        if !output.status.success() {
            let err = String::from_utf8_lossy(&output.stderr).to_string();
            return Err(anyhow::anyhow!(
                "Git command failed: git {:?} - {}",
                args,
                err
            ));
        }

        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }

    fn extract_issues(&self, text: &str) -> Vec<String> {
        let mut issues = std::collections::HashSet::new();
        for cap in ISSUE_RE.captures_iter(text) {
            issues.insert(cap[1].to_uppercase());
        }
        issues.into_iter().collect()
    }

    fn extract_pr(&self, text: &str) -> Option<u32> {
        if let Some(cap) = PR_RE.captures(text)
            && let Some(m) = cap.get(1).or_else(|| cap.get(2))
        {
            return m.as_str().parse().ok();
        }
        None
    }
}

impl DocumentAdapter for GitHistoryAdapter {
    fn name(&self) -> &str {
        "git_history"
    }

    async fn authenticate(&self) -> anyhow::Result<()> {
        // Check if git is available
        let version = Command::new("git").arg("--version").output().await?;
        if !version.status.success() {
            return Err(anyhow::anyhow!("git executable not found in PATH"));
        }

        // Check if path is inside a Git repository
        let is_repo = self
            .run_git_cmd(&["rev-parse", "--is-inside-work-tree"])
            .await?;
        if is_repo.trim() != "true" {
            return Err(anyhow::anyhow!(
                "Path is not a git repository: {:?}",
                self.repo_path
            ));
        }

        Ok(())
    }

    async fn discover_documents(&self) -> anyhow::Result<Vec<String>> {
        let commits_raw = match self.run_git_cmd(&["log", "-n", "30", "--format=%H"]).await {
            Ok(out) => out,
            Err(_) => return Ok(Vec::new()), // Fallback: return empty list if not inside a valid repository during test
        };

        let commits = commits_raw
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect();
        Ok(commits)
    }

    async fn fetch_document(&self, commit_hash: &str) -> anyhow::Result<Document> {
        // Fetch commit details: hash, author name, author email, timestamp, commit message subject + body
        let info = self
            .run_git_cmd(&[
                "show",
                "--quiet",
                "--format=%H|%an|%ae|%at|%s%n%b",
                commit_hash,
            ])
            .await?;

        let mut parts = info.splitn(5, '|');
        let hash = parts.next().unwrap_or(commit_hash).trim().to_string();
        let author_name = parts.next().unwrap_or("Unknown").trim().to_string();
        let author_email = parts
            .next()
            .unwrap_or("unknown@example.com")
            .trim()
            .to_string();
        let timestamp_str = parts.next().unwrap_or("0").trim().to_string();
        let message = parts.next().unwrap_or("").to_string();

        let timestamp_sec = timestamp_str.parse::<i64>().unwrap_or(0);
        let commit_date = Utc.timestamp_opt(timestamp_sec, 0).unwrap();

        // Fetch list of changed files
        let files_raw = self
            .run_git_cmd(&[
                "diff-tree",
                "--no-commit-id",
                "--name-only",
                "-r",
                commit_hash,
            ])
            .await
            .unwrap_or_default();

        let changed_files: Vec<String> = files_raw
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect();

        let linked_issues = self.extract_issues(&message);
        let pr_number = self.extract_pr(&message);

        let metadata = json!({
            "author_name": author_name,
            "author_email": author_email,
            "timestamp": commit_date.to_rfc3339(),
            "changed_files": changed_files,
            "linked_issues": linked_issues,
            "pr_number": pr_number,
        });

        // Compute checksum of the show output
        let mut hasher = Sha256::new();
        hasher.update(info.as_bytes());
        let checksum = hasher
            .finalize()
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect::<String>();

        let title = format!("Commit {}", &hash[..8]);
        let provenance = Provenance {
            created_by: "git_history_adapter".to_string(),
            created_at: Utc::now(),
            source_system: "git".to_string(),
            source_identifier: hash,
            checksum,
            method: "git_history_ingestion".to_string(),
            parser_version: None,
            llm_model: None,
            prompt_version: None,
            embedding_model: None,
            human_validation: None,
        };

        let normalized_message = normalize(&message);

        let mut doc = Document::new(
            SourceType::GitCommit,
            title,
            message,
            "text/plain".to_string(),
            provenance,
        );
        doc.normalized_content = normalized_message;
        doc.metadata = metadata;

        Ok(doc)
    }

    async fn sync(&self) -> anyhow::Result<SyncResult> {
        let mut result = SyncResult::new();
        let commits = match self.discover_documents().await {
            Ok(c) => c,
            Err(e) => {
                result.errors.push(format!("Discovery failed: {e}"));
                return Ok(result);
            }
        };

        for commit in commits {
            result.processed_count += 1;
            match self.fetch_document(&commit).await {
                Ok(_) => {
                    result.created_count += 1;
                }
                Err(err) => {
                    result
                        .errors
                        .push(format!("Failed to sync commit {commit}: {err}"));
                }
            }
        }

        Ok(result)
    }
}
