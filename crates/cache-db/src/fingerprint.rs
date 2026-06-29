use std::path::Path;

use reliq_workspace::IndexResult;
use sha2::{Digest, Sha256};

pub fn index_fingerprint(result: &IndexResult, ignore_dirs: Option<&[String]>) -> String {
    let mut parts = vec![
        result.root.clone(),
        ignore_dirs
            .map(|d| {
                let mut sorted = d.to_vec();
                sorted.sort();
                sorted.join(",")
            })
            .unwrap_or_default(),
    ];
    let mut files = result.files.clone();
    files.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));
    for entry in &files {
        parts.push(format!(
            "{}:{}:{}",
            entry.relative_path, entry.modified_ts, entry.size_bytes
        ));
    }
    let digest = Sha256::digest(parts.join("\n").as_bytes());
    format!("{:x}", digest)[..32].to_string()
}

pub fn file_sig(path: &Path) -> std::io::Result<(f64, u64)> {
    let meta = std::fs::metadata(path)?;
    let mtime = meta
        .modified()?
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0);
    Ok((mtime, meta.len()))
}
