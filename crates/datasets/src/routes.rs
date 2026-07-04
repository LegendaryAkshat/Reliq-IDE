//! Dataset API routes — reads from live mainframe FTP when a terminal session is active.

use serde::Deserialize;
use serde_json::{Value, json};

pub fn handle_datasets_route(
    parts: &[&str],
    method: &str,
    body: Option<Value>,
) -> Result<Value, String> {
    if parts.len() == 2 {
        return list_datasets(body);
    }

    if parts.len() == 4 && parts[3] == "members" {
        return list_members(parts[2]);
    }

    if parts.len() == 4 && parts[3] == "canonical" {
        let dataset_name = parts[2].to_uppercase();
        if method == "GET" {
            let content = read_dataset_content(&dataset_name)?;
            return Ok(json!({
                "content": content,
                "content_etag": format!("etag-{:x}", hash_str(&content)),
                "mtime_token": chrono::Utc::now().to_rfc3339(),
            }));
        }
        if method == "PUT" {
            return write_dataset_content(&dataset_name, body);
        }
        return Ok(json!({ "status": "saved" }));
    }

    if parts.len() == 3 {
        let content = read_dataset_content(&parts[2].to_uppercase())?;
        return Ok(json!({ "content": content }));
    }

    Err(format!("Unknown datasets route: {}", parts.join("/")))
}

fn list_datasets(body: Option<Value>) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct ListReq {
        pattern: Option<Vec<String>>,
    }
    let patterns: Vec<String> = body
        .and_then(|b| serde_json::from_value::<ListReq>(b).ok())
        .and_then(|r| r.pattern)
        .unwrap_or_else(|| vec!["*".to_string()]);

    let mut ftp = reliq_terminal::open_ftp()?;
    let mut datasets = Vec::new();
    for pat in patterns {
        for name in ftp.list_datasets(&pat)? {
            if datasets
                .iter()
                .any(|d: &Value| d["name"].as_str() == Some(&name))
            {
                continue;
            }
            datasets.push(json!({
                "name": name,
                "dsorg": if name.contains('(') { "PO" } else { "PS" },
                "recfm": "FB",
                "lrecl": 80,
            }));
        }
    }
    Ok(json!({ "datasets": datasets, "denied_patterns": [] }))
}

fn list_members(dataset_name: &str) -> Result<Value, String> {
    let mut ftp = reliq_terminal::open_ftp()?;
    let names = ftp.list_members(&dataset_name.to_uppercase())?;
    let members: Vec<Value> = names
        .into_iter()
        .map(|name| {
            json!({
                "name": name,
                "version": "01.00",
                "changed": chrono::Utc::now().format("%Y/%m/%d %H:%M:%S").to_string(),
                "size": 0,
            })
        })
        .collect();
    Ok(json!({ "members": members }))
}

fn read_dataset_content(dataset_name: &str) -> Result<String, String> {
    if reliq_terminal::is_connected() {
        let mut ftp = reliq_terminal::open_ftp()?;
        return ftp.read_dataset(dataset_name);
    }
    Ok(fallback_content(dataset_name))
}

fn write_dataset_content(dataset_name: &str, body: Option<Value>) -> Result<Value, String> {
    #[derive(Deserialize)]
    struct PutReq {
        content: String,
        if_match: Option<String>,
    }
    let req: PutReq = serde_json::from_value(body.ok_or("Invalid dataset write payload")?)
        .map_err(|_| "Invalid dataset write payload".to_string())?;

    if reliq_terminal::is_connected() {
        let mut ftp = reliq_terminal::open_ftp()?;
        let dsn = format!("'{dataset_name}'");
        ftp.store_dataset(&dsn, &req.content)?;
        return Ok(json!({ "status": "saved", "dataset": dataset_name }));
    }

    let _ = req.if_match;
    Ok(json!({ "status": "saved", "dataset": dataset_name, "mode": "offline" }))
}

fn hash_str(s: &str) -> u64 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut h = DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

fn fallback_content(dataset_name: &str) -> String {
    if dataset_name.contains("HELLO") {
        "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. HELLO.\n       PROCEDURE DIVISION.\n           DISPLAY 'HELLO WORLD'.\n           STOP RUN.\n".into()
    } else {
        "/* Connect to mainframe to load dataset content */".into()
    }
}
