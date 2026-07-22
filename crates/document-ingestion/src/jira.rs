//! Jira Cloud/Server read adapter (HTTP).
//!
//! Configure with `RELIQ_JIRA_BASE_URL` and `RELIQ_JIRA_TOKEN` (Bearer or PAT).
//! When unset, search returns empty with a clear message.

use reliq_knowledge::{Document, Provenance, SourceType};
use serde_json::Value;

use crate::adapter::{DocumentAdapter, SyncResult};

pub struct JiraAdapter {
    base_url: Option<String>,
    token: Option<String>,
}

impl JiraAdapter {
    pub fn from_env() -> Self {
        Self {
            base_url: std::env::var("RELIQ_JIRA_BASE_URL")
                .ok()
                .map(|s| s.trim().trim_end_matches('/').to_string())
                .filter(|s| !s.is_empty()),
            token: std::env::var("RELIQ_JIRA_TOKEN")
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty()),
        }
    }

    pub fn is_configured(&self) -> bool {
        self.base_url.is_some() && self.token.is_some()
    }

    pub fn config_message(&self) -> String {
        if self.is_configured() {
            "Jira adapter configured".into()
        } else {
            "Jira not configured: set RELIQ_JIRA_BASE_URL and RELIQ_JIRA_TOKEN".into()
        }
    }

    /// Search issues via JQL /rest/api/2/search?jql=text~"q"
    pub async fn search(&self, query: &str) -> anyhow::Result<Vec<ExternalDocHit>> {
        if !self.is_configured() {
            return Ok(vec![]);
        }
        let base = self.base_url.as_ref().unwrap();
        let token = self.token.as_ref().unwrap();
        let jql = format!("text ~ \"{}\"", query.replace('"', "\\\""));
        let url = format!(
            "{}/rest/api/2/search?jql={}&maxResults=25",
            base,
            urlencoding_lite(&jql)
        );
        let client = reqwest::Client::new();
        let resp = client
            .get(&url)
            .bearer_auth(token)
            .header("Accept", "application/json")
            .send()
            .await?;
        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            anyhow::bail!("Jira search failed ({status}): {body}");
        }
        let data: Value = resp.json().await?;
        let mut hits = Vec::new();
        if let Some(issues) = data.get("issues").and_then(|v| v.as_array()) {
            for issue in issues {
                let key = issue
                    .get("key")
                    .and_then(|v| v.as_str())
                    .unwrap_or("UNKNOWN");
                let fields = issue.get("fields").cloned().unwrap_or(Value::Null);
                let summary = fields
                    .get("summary")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let description = fields
                    .get("description")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                hits.push(ExternalDocHit {
                    source: "jira".into(),
                    id: key.to_string(),
                    title: format!("{key}: {summary}"),
                    snippet: description.chars().take(280).collect(),
                    url: format!("{base}/browse/{key}"),
                });
            }
        }
        Ok(hits)
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ExternalDocHit {
    pub source: String,
    pub id: String,
    pub title: String,
    pub snippet: String,
    pub url: String,
}

fn urlencoding_lite(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            b' ' => "+".to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

impl DocumentAdapter for JiraAdapter {
    fn name(&self) -> &str {
        "jira"
    }

    async fn authenticate(&self) -> anyhow::Result<()> {
        if !self.is_configured() {
            anyhow::bail!("{}", self.config_message());
        }
        Ok(())
    }

    async fn discover_documents(&self) -> anyhow::Result<Vec<String>> {
        Ok(self
            .search("order by updated DESC")
            .await?
            .into_iter()
            .map(|h| h.id)
            .collect())
    }

    async fn fetch_document(&self, id: &str) -> anyhow::Result<Document> {
        if !self.is_configured() {
            anyhow::bail!("{}", self.config_message());
        }
        let hits = self.search(id).await?;
        let hit = hits
            .into_iter()
            .find(|h| h.id.eq_ignore_ascii_case(id))
            .ok_or_else(|| anyhow::anyhow!("Jira issue not found: {id}"))?;
        Ok(Document::new(
            SourceType::JiraTicket,
            hit.title.clone(),
            hit.snippet.clone(),
            "text/plain".into(),
            Provenance::new_system("jira_adapter", "jira", &hit.id, "", "http_fetch"),
        ))
    }

    async fn sync(&self) -> anyhow::Result<SyncResult> {
        let mut result = SyncResult::new();
        if !self.is_configured() {
            result.errors.push(self.config_message());
            return Ok(result);
        }
        let docs = self.discover_documents().await?;
        result.processed_count = docs.len();
        Ok(result)
    }
}
