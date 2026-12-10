//! Confluence Cloud/Server read adapter (HTTP).
//!
//! Configure with `RELIQ_CONFLUENCE_BASE_URL` and `RELIQ_CONFLUENCE_TOKEN`.
//! When unset, search returns empty with a clear message.

use reliq_knowledge::{Document, Provenance, SourceType};
use serde_json::Value;

use crate::adapter::{DocumentAdapter, SyncResult};
use crate::jira::{ExternalDocHit, JiraAdapter};

pub struct ConfluenceAdapter {
    base_url: Option<String>,
    token: Option<String>,
}

impl ConfluenceAdapter {
    pub fn from_env() -> Self {
        Self {
            base_url: std::env::var("RELIQ_CONFLUENCE_BASE_URL")
                .ok()
                .map(|s| s.trim().trim_end_matches('/').to_string())
                .filter(|s| !s.is_empty()),
            token: std::env::var("RELIQ_CONFLUENCE_TOKEN")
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
            "Confluence adapter configured".into()
        } else {
            "Confluence not configured: set RELIQ_CONFLUENCE_BASE_URL and RELIQ_CONFLUENCE_TOKEN"
                .into()
        }
    }

    /// CQL search via /rest/api/content/search?cql=text~"q"
    pub async fn search(&self, query: &str) -> anyhow::Result<Vec<ExternalDocHit>> {
        if !self.is_configured() {
            return Ok(vec![]);
        }
        let base = self.base_url.as_ref().unwrap();
        let token = self.token.as_ref().unwrap();
        let cql = format!("text ~ \"{}\"", query.replace('"', "\\\""));
        let url = format!(
            "{}/rest/api/content/search?cql={}&limit=25",
            base,
            encode_query(&cql)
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
            anyhow::bail!("Confluence search failed ({status}): {body}");
        }
        let data: Value = resp.json().await?;
        let mut hits = Vec::new();
        if let Some(results) = data.get("results").and_then(|v| v.as_array()) {
            for page in results {
                let id = page.get("id").and_then(|v| v.as_str()).unwrap_or("");
                let title = page
                    .get("title")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Untitled")
                    .to_string();
                let link = page
                    .pointer("/_links/webui")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let url = if link.starts_with("http") {
                    link.to_string()
                } else {
                    format!("{base}{link}")
                };
                hits.push(ExternalDocHit {
                    source: "confluence".into(),
                    id: id.to_string(),
                    title,
                    snippet: page
                        .pointer("/excerpt")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .chars()
                        .take(280)
                        .collect(),
                    url,
                });
            }
        }
        Ok(hits)
    }
}

fn encode_query(s: &str) -> String {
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

impl DocumentAdapter for ConfluenceAdapter {
    fn name(&self) -> &str {
        "confluence"
    }

    async fn authenticate(&self) -> anyhow::Result<()> {
        if !self.is_configured() {
            anyhow::bail!("{}", self.config_message());
        }
        Ok(())
    }

    async fn discover_documents(&self) -> anyhow::Result<Vec<String>> {
        Ok(self
            .search("type=page")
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
            .find(|h| h.id == id)
            .ok_or_else(|| anyhow::anyhow!("Confluence page not found: {id}"))?;
        Ok(Document::new(
            SourceType::ConfluencePage,
            hit.title.clone(),
            hit.snippet.clone(),
            "text/plain".into(),
            Provenance::new_system(
                "confluence_adapter",
                "confluence",
                &hit.id,
                "",
                "http_fetch",
            ),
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

/// Combined search across Jira + Confluence adapters.
pub async fn search_external_docs(query: &str) -> ExternalDocsResponse {
    let jira = JiraAdapter::from_env();
    let confluence = ConfluenceAdapter::from_env();
    let mut messages = Vec::new();
    let mut docs = Vec::new();

    if !jira.is_configured() {
        messages.push(jira.config_message());
    } else {
        match jira.search(query).await {
            Ok(hits) => docs.extend(hits),
            Err(e) => messages.push(format!("Jira error: {e}")),
        }
    }

    if !confluence.is_configured() {
        messages.push(confluence.config_message());
    } else {
        match confluence.search(query).await {
            Ok(hits) => docs.extend(hits),
            Err(e) => messages.push(format!("Confluence error: {e}")),
        }
    }

    ExternalDocsResponse {
        query: query.to_string(),
        documents: docs,
        messages,
        jira_configured: jira.is_configured(),
        confluence_configured: confluence.is_configured(),
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ExternalDocsResponse {
    pub query: String,
    pub documents: Vec<ExternalDocHit>,
    pub messages: Vec<String>,
    pub jira_configured: bool,
    pub confluence_configured: bool,
}
