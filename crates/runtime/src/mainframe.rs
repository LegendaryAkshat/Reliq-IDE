//! Remote mainframe runtime adapter.
//!
//! Talks to a z/OS operations gateway over HTTP (JES job status/spool/rerun,
//! connection profiles, and dataset ACLs). The gateway contract mirrors the
//! router surface one-to-one:
//!
//! | Runtime call                     | HTTP request                                   |
//! |----------------------------------|------------------------------------------------|
//! | `list_connections`               | `GET  {base}/connections`                      |
//! | `connect(id)`                    | `POST {base}/connections/{id}/connect`         |
//! | `enrich_job(entity)`             | `GET  {base}/jobs/{name}`                       |
//! | `generate_spool(name)`           | `GET  {base}/jobs/{name}/spool`                |
//! | `rerun_job(id)`                  | `POST {base}/jobs/{id}/rerun`                   |
//! | `dataset_permissions(name)`      | `GET  {base}/datasets/{name}/permissions`      |
//!
//! The endpoint and credentials are the only configurable parts. When the
//! gateway is unreachable or returns an error, every method degrades to an
//! honest error-shaped payload (never fabricated success), so the UI can show
//! the failure instead of silently displaying simulated data.

use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

use crate::MainframeRuntime;

const DEFAULT_TIMEOUT_SECS: u64 = 30;

/// Connection + credential configuration for a mainframe gateway.
///
/// Constructed from the environment via [`MainframeConfig::from_env`]. Only the
/// URL and credentials vary between deployments.
#[derive(Debug, Clone)]
pub struct MainframeConfig {
    /// Base URL of the operations gateway, e.g. `https://zos-gw.internal/api`.
    pub base_url: String,
    /// Optional bearer token (`Authorization: Bearer …`). Takes precedence over
    /// basic auth when both are present.
    pub api_key: Option<String>,
    /// Optional basic-auth username.
    pub username: Option<String>,
    /// Optional basic-auth password.
    pub password: Option<String>,
    /// Per-request timeout in seconds.
    pub timeout_secs: u64,
}

fn is_truthy(value: &str) -> bool {
    matches!(
        value.trim().to_ascii_lowercase().as_str(),
        "1" | "true" | "yes" | "on"
    )
}

impl MainframeConfig {
    /// Read configuration from process environment variables.
    ///
    /// Returns `None` (so the caller falls back to the mock runtime) when the
    /// mainframe API is disabled or misconfigured.
    pub fn from_env() -> Option<Self> {
        Self::parse(|key| std::env::var(key).ok())
    }

    /// Environment-agnostic parser used by [`from_env`](Self::from_env) and tests.
    fn parse(get: impl Fn(&str) -> Option<String>) -> Option<Self> {
        let enabled = get("RELIQ_USE_MAINFRAME_API")
            .map(|v| is_truthy(&v))
            .unwrap_or(false);
        if !enabled {
            return None;
        }

        let base_url = get("RELIQ_MAINFRAME_API_URL")
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());
        let Some(base_url) = base_url else {
            tracing::warn!(
                "RELIQ_USE_MAINFRAME_API is enabled but RELIQ_MAINFRAME_API_URL is empty; \
                 falling back to the mock runtime"
            );
            return None;
        };

        let api_key = get("RELIQ_MAINFRAME_API_KEY")
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());
        let username = get("RELIQ_MAINFRAME_API_USER")
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());
        // Passwords are used verbatim (they may contain leading/trailing spaces).
        let password = get("RELIQ_MAINFRAME_API_PASSWORD").filter(|v| !v.is_empty());
        let timeout_secs = get("RELIQ_MAINFRAME_API_TIMEOUT_SECS")
            .and_then(|v| v.trim().parse::<u64>().ok())
            .filter(|&n| n > 0)
            .unwrap_or(DEFAULT_TIMEOUT_SECS);

        Some(Self {
            base_url,
            api_key,
            username,
            password,
            timeout_secs,
        })
    }

    /// Human-readable host for error messages (scheme + authority, no path).
    fn display_host(&self) -> String {
        let trimmed = self.base_url.trim_end_matches('/');
        match trimmed.split_once("://") {
            Some((scheme, rest)) => {
                let authority = rest.split('/').next().unwrap_or(rest);
                format!("{scheme}://{authority}")
            }
            None => trimmed.split('/').next().unwrap_or(trimmed).to_string(),
        }
    }
}

/// HTTP-backed mainframe runtime.
#[derive(Debug, Clone)]
pub struct MainframeApiRuntime {
    config: MainframeConfig,
    client: reqwest::blocking::Client,
}

impl MainframeApiRuntime {
    /// Build a new adapter from the given configuration.
    pub fn new(config: MainframeConfig) -> Self {
        let client = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(config.timeout_secs))
            .user_agent(concat!("reliq-runtime/", env!("CARGO_PKG_VERSION")))
            .build()
            .unwrap_or_else(|_| reqwest::blocking::Client::new());
        Self { config, client }
    }

    fn url(&self, path: &str) -> String {
        format!(
            "{}/{}",
            self.config.base_url.trim_end_matches('/'),
            path.trim_start_matches('/')
        )
    }

    fn with_auth(
        &self,
        builder: reqwest::blocking::RequestBuilder,
    ) -> reqwest::blocking::RequestBuilder {
        if let Some(key) = &self.config.api_key {
            builder.bearer_auth(key)
        } else if let Some(user) = &self.config.username {
            builder.basic_auth(user, self.config.password.clone())
        } else {
            builder
        }
    }

    fn send(&self, builder: reqwest::blocking::RequestBuilder) -> Result<Value, String> {
        let response = self
            .with_auth(builder)
            .send()
            .map_err(|e| format!("mainframe gateway request failed: {e}"))?;
        let status = response.status();
        if !status.is_success() {
            let body: String = response
                .text()
                .unwrap_or_default()
                .chars()
                .take(300)
                .collect();
            return Err(format!("mainframe gateway returned {status}: {body}"));
        }
        response
            .json::<Value>()
            .map_err(|e| format!("invalid JSON from mainframe gateway: {e}"))
    }

    fn get(&self, path: &str) -> Result<Value, String> {
        self.send(self.client.get(self.url(path)))
    }

    fn post(&self, path: &str, body: Value) -> Result<Value, String> {
        self.send(self.client.post(self.url(path)).json(&body))
    }
}

fn now_rfc3339() -> String {
    chrono::Utc::now().to_rfc3339()
}

fn job_name(job_entity: &Value) -> String {
    job_entity
        .get("name")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("UNKNOWN")
        .to_string()
}

/// Extract an array from either a bare array response or `{ key: [...] }`.
fn extract_array(value: Value, key: &str) -> Vec<Value> {
    match value {
        Value::Array(items) => items,
        Value::Object(mut map) => match map.remove(key) {
            Some(Value::Array(items)) => items,
            _ => Vec::new(),
        },
        _ => Vec::new(),
    }
}

/// Merge gateway-supplied job metadata over the estate entity, guaranteeing the
/// identity fields the UI relies on (`id`, `name`, `job_id`, `kind`,
/// `source_files`) are always present.
fn merge_job(job_entity: &Value, remote: Value) -> Value {
    let name = job_name(job_entity);
    let mut merged = match remote {
        Value::Object(map) => map,
        _ => serde_json::Map::new(),
    };
    let ensure = |m: &mut serde_json::Map<String, Value>, k: &str, fallback: Value| {
        if !m.contains_key(k) {
            m.insert(k.to_string(), fallback);
        }
    };
    ensure(
        &mut merged,
        "id",
        job_entity.get("id").cloned().unwrap_or(json!(name)),
    );
    ensure(&mut merged, "name", json!(name));
    ensure(&mut merged, "job_id", json!(name));
    ensure(
        &mut merged,
        "kind",
        job_entity.get("kind").cloned().unwrap_or(json!("jcl_job")),
    );
    ensure(
        &mut merged,
        "source_files",
        job_entity.get("source_files").cloned().unwrap_or(json!([])),
    );
    Value::Object(merged)
}

impl MainframeRuntime for MainframeApiRuntime {
    fn list_connections(&self) -> Vec<Value> {
        match self.get("connections") {
            Ok(value) => extract_array(value, "connections"),
            Err(error) => {
                tracing::warn!(%error, "mainframe list_connections failed");
                vec![json!({
                    "id": "mainframe-gateway",
                    "name": "Mainframe Gateway",
                    "type": "mainframe",
                    "host": self.config.display_host(),
                    "status": "error",
                    "message": error,
                })]
            }
        }
    }

    fn connect(&self, connection_id: &str) -> Value {
        let path = format!("connections/{connection_id}/connect");
        match self.post(&path, json!({})) {
            Ok(value) => value,
            Err(error) => {
                tracing::warn!(%error, connection_id, "mainframe connect failed");
                json!({
                    "id": connection_id,
                    "status": "error",
                    "message": error,
                    "last_tested": now_rfc3339(),
                })
            }
        }
    }

    fn enrich_job(&self, job_entity: &Value, _index: usize) -> Value {
        let name = job_name(job_entity);
        match self.get(&format!("jobs/{name}")) {
            Ok(remote) => merge_job(job_entity, remote),
            Err(error) => {
                tracing::warn!(%error, job = %name, "mainframe enrich_job failed");
                json!({
                    "id": job_entity.get("id").cloned().unwrap_or(json!(name)),
                    "name": name,
                    "job_id": name,
                    "kind": job_entity.get("kind").cloned().unwrap_or(json!("jcl_job")),
                    "status": "unknown",
                    "owner": "—",
                    "class": "—",
                    "queue": "—",
                    "return_code": Value::Null,
                    "elapsed": "—",
                    "progress": 0,
                    "source_files": job_entity.get("source_files").cloned().unwrap_or(json!([])),
                    "ai_insight": format!("Live JES status unavailable: {error}"),
                })
            }
        }
    }

    fn pipeline_counts(&self, jobs: &[Value]) -> Value {
        // Authoritative counts derived from the enriched job statuses. Unlike
        // the mock, nothing is fabricated — `archived` only counts real
        // archived jobs.
        let mut counts = serde_json::Map::new();
        for key in [
            "queued",
            "running",
            "output",
            "completed",
            "failed",
            "archived",
        ] {
            counts.insert(key.to_string(), json!(0));
        }
        for job in jobs {
            let status = job
                .get("status")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown");
            let key = if status == "scheduled" {
                "queued"
            } else {
                status
            };
            if let Some(entry) = counts.get_mut(key) {
                *entry = json!(entry.as_i64().unwrap_or(0) + 1);
            }
        }
        Value::Object(counts)
    }

    fn generate_spool(
        &self,
        job_name: &str,
        source_file: Option<&str>,
        root: Option<&Path>,
    ) -> Value {
        match self.get(&format!("jobs/{job_name}/spool")) {
            Ok(value) => value,
            Err(error) => {
                tracing::warn!(%error, job = job_name, "mainframe spool fetch failed");
                let mut sections = vec![json!({
                    "id": "jes",
                    "title": "JES2 LOG",
                    "lines": [format!("*** Spool unavailable: {error} ***")],
                })];
                // Fall back to showing the submitted JCL from the workspace so
                // the operator still has context.
                if let (Some(sf), Some(dir)) = (source_file, root)
                    && let Ok(contents) = std::fs::read_to_string(dir.join(sf))
                {
                    let lines: Vec<Value> = contents.lines().map(|l| json!(l)).collect();
                    sections.push(json!({
                        "id": "jcl",
                        "title": "SUBMITTED JCL",
                        "lines": lines,
                    }));
                }
                json!({
                    "job_id": job_name,
                    "sections": sections,
                    "full_text": format!("Spool unavailable: {error}"),
                })
            }
        }
    }

    fn rerun_job(&self, job_id: &str) -> Value {
        match self.post(&format!("jobs/{job_id}/rerun"), json!({})) {
            Ok(value) => value,
            Err(error) => {
                tracing::warn!(%error, job_id, "mainframe rerun failed");
                json!({
                    "job_id": job_id,
                    "status": "error",
                    "message": format!("Re-run failed: {error}"),
                })
            }
        }
    }

    fn dataset_permissions(&self, dataset_name: &str) -> Value {
        match self.get(&format!("datasets/{dataset_name}/permissions")) {
            Ok(value) => value,
            Err(error) => {
                tracing::warn!(%error, dataset = dataset_name, "mainframe dataset permissions failed");
                json!({
                    "dataset": dataset_name,
                    "label": "Permissions unavailable",
                    "entries": [],
                    "error": error,
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_without_flag() {
        let cfg = MainframeConfig::parse(|_| None);
        assert!(cfg.is_none());
    }

    #[test]
    fn disabled_when_flag_false() {
        let cfg = MainframeConfig::parse(|k| match k {
            "RELIQ_USE_MAINFRAME_API" => Some("false".to_string()),
            "RELIQ_MAINFRAME_API_URL" => Some("https://gw.internal".to_string()),
            _ => None,
        });
        assert!(cfg.is_none());
    }

    #[test]
    fn disabled_when_url_missing() {
        let cfg = MainframeConfig::parse(|k| match k {
            "RELIQ_USE_MAINFRAME_API" => Some("1".to_string()),
            _ => None,
        });
        assert!(cfg.is_none());
    }

    #[test]
    fn parses_full_config() {
        let cfg = MainframeConfig::parse(|k| match k {
            "RELIQ_USE_MAINFRAME_API" => Some("yes".to_string()),
            "RELIQ_MAINFRAME_API_URL" => Some("  https://zos-gw.internal/api/  ".to_string()),
            "RELIQ_MAINFRAME_API_KEY" => Some("tok-123".to_string()),
            "RELIQ_MAINFRAME_API_TIMEOUT_SECS" => Some("5".to_string()),
            _ => None,
        })
        .expect("config should parse");
        assert_eq!(cfg.base_url, "https://zos-gw.internal/api/");
        assert_eq!(cfg.api_key.as_deref(), Some("tok-123"));
        assert_eq!(cfg.timeout_secs, 5);
        assert_eq!(cfg.display_host(), "https://zos-gw.internal");
    }

    #[test]
    fn url_join_normalizes_slashes() {
        let rt = MainframeApiRuntime::new(MainframeConfig {
            base_url: "https://gw.internal/api/".to_string(),
            api_key: None,
            username: None,
            password: None,
            timeout_secs: 5,
        });
        assert_eq!(rt.url("connections"), "https://gw.internal/api/connections");
        assert_eq!(
            rt.url("/jobs/PAYRUN"),
            "https://gw.internal/api/jobs/PAYRUN"
        );
    }

    #[test]
    fn unreachable_gateway_degrades_honestly() {
        // 127.0.0.1:1 refuses connections instantly (no external network).
        let rt = MainframeApiRuntime::new(MainframeConfig {
            base_url: "http://127.0.0.1:1".to_string(),
            api_key: None,
            username: None,
            password: None,
            timeout_secs: 2,
        });

        let connect = rt.connect("reliq-dev");
        assert_eq!(connect["status"], "error");
        assert_eq!(connect["id"], "reliq-dev");

        let conns = rt.list_connections();
        assert_eq!(conns.len(), 1);
        assert_eq!(conns[0]["status"], "error");

        let job = rt.enrich_job(&json!({"name": "PAYRUN042"}), 0);
        assert_eq!(job["status"], "unknown");
        assert_eq!(job["job_id"], "PAYRUN042");

        let rerun = rt.rerun_job("PAYRUN042");
        assert_eq!(rerun["status"], "error");
    }

    #[test]
    fn pipeline_counts_are_real() {
        let rt = MainframeApiRuntime::new(MainframeConfig {
            base_url: "http://127.0.0.1:1".to_string(),
            api_key: None,
            username: None,
            password: None,
            timeout_secs: 2,
        });
        let jobs = vec![
            json!({"status": "running"}),
            json!({"status": "running"}),
            json!({"status": "completed"}),
            json!({"status": "scheduled"}),
        ];
        let counts = rt.pipeline_counts(&jobs);
        assert_eq!(counts["running"], 2);
        assert_eq!(counts["completed"], 1);
        assert_eq!(counts["queued"], 1); // scheduled maps to queued
        assert_eq!(counts["archived"], 0); // never fabricated
    }
}
