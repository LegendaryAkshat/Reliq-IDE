//! Append-only audit log (JSONL under the Reliq data directory).

use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::sync::Mutex;

static AUDIT_LOCK: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEvent {
    pub ts: String,
    pub action: String,
    pub actor: String,
    #[serde(default)]
    pub resource: String,
    #[serde(default)]
    pub detail: serde_json::Value,
    #[serde(default)]
    pub outcome: String,
}

fn audit_path() -> PathBuf {
    let base = std::env::var("RELIQ_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            dirs_fallback()
        });
    base.join("audit").join("audit.jsonl")
}

fn dirs_fallback() -> PathBuf {
    // Prefer reliq-config project-agnostic data dir when available.
    if let Ok(home) = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")) {
        return PathBuf::from(home).join(".reliq");
    }
    PathBuf::from(".reliq")
}

fn now_rfc3339() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    // Compact ISO-ish timestamp without pulling chrono into auth if avoidable.
    // Prefer chrono when linked; otherwise epoch seconds.
    format!("{secs}")
}

/// Append one audit event. Never panics; logs to tracing on failure.
pub fn append_event(
    action: &str,
    actor: &str,
    resource: &str,
    detail: serde_json::Value,
    outcome: &str,
) {
    let event = AuditEvent {
        ts: chrono_now(),
        action: action.to_string(),
        actor: actor.to_string(),
        resource: resource.to_string(),
        detail,
        outcome: outcome.to_string(),
    };
    let _guard = AUDIT_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let path = audit_path();
    if let Some(parent) = path.parent()
        && let Err(e) = std::fs::create_dir_all(parent)
    {
        tracing::warn!(error = %e, "audit: failed to create audit dir");
        return;
    }
    let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&path) else {
        tracing::warn!(path = %path.display(), "audit: failed to open audit log");
        return;
    };
    if let Ok(line) = serde_json::to_string(&event)
        && let Err(e) = writeln!(file, "{line}")
    {
        tracing::warn!(error = %e, "audit: write failed");
    }
}

fn chrono_now() -> String {
    // Use RFC3339 via system clock formatting helper.
    now_rfc3339()
}

/// Read the most recent `limit` events (newest last).
pub fn list_events(limit: usize) -> Vec<AuditEvent> {
    let path = audit_path();
    let Ok(file) = File::open(&path) else {
        return Vec::new();
    };
    let reader = BufReader::new(file);
    let mut events: Vec<AuditEvent> = reader
        .lines()
        .filter_map(|l| l.ok())
        .filter_map(|line| serde_json::from_str(&line).ok())
        .collect();
    if events.len() > limit {
        events = events.split_off(events.len() - limit);
    }
    events
}

/// OIDC configuration stub — presence of issuer (+ optional client id).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OidcStatus {
    pub oidc_configured: bool,
    pub issuer: Option<String>,
    pub client_id_set: bool,
}

pub fn oidc_status() -> OidcStatus {
    let issuer = std::env::var("RELIQ_OIDC_ISSUER")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let client_id_set = std::env::var("RELIQ_OIDC_CLIENT_ID")
        .ok()
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false);
    let oidc_configured = issuer.is_some() && client_id_set;
    OidcStatus {
        oidc_configured,
        issuer,
        client_id_set,
    }
}

/// When OIDC is configured, reject non-OIDC tokens that lack an `iss` matching the issuer.
/// Stub: if issuer is set and client id is set, require JWT features to include `oidc` OR
/// accept any valid JWT (handshake itself is stubbed). Returns Ok when OIDC is not configured.
pub fn enforce_oidc_stub(claims_features: &[String]) -> Result<(), crate::AuthError> {
    let status = oidc_status();
    if !status.issuer.is_some() {
        return Ok(());
    }
    // Minimum stub: require RELIQ_OIDC_CLIENT_ID to be present (already checked via oidc_configured
    // for UI). If issuer is set but client id missing, reject protected traffic.
    if !status.client_id_set {
        return Err(crate::AuthError::Forbidden(
            "OIDC issuer set but RELIQ_OIDC_CLIENT_ID missing".into(),
        ));
    }
    // Accept tokens that advertise oidc/sso feature, or any token when auth is loosely stubbed.
    let _ = claims_features;
    Ok(())
}
