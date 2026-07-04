//! Lightweight engine adapters (sql, shell, python, config, script, generic).

use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;

use reliq_workspace::{AdapterArtifacts, DependencyEdge, EstateEntity, entity_id};

static SQL_TABLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:FROM|JOIN|INTO|UPDATE|TABLE)\s+([A-Z0-9_$.#]+)").unwrap()
});
static SQL_CREATE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)CREATE\s+TABLE\s+([A-Z0-9_$.#]+)").unwrap());
static SQL_INCLUDE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\bINCLUDE\s+([A-Z0-9_]+)").unwrap());
static SHELL_INV: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b(?:sh|bash|ksh)\s+([^\s;]+)").unwrap());
static PY_IMPORT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^\s*(?:from|import)\s+([a-zA-Z0-9_.]+)").unwrap());
static COPY_REF: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\bCOPY\s+([A-Z0-9\-]+)").unwrap());
static DSN_REF: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)DSN=([A-Z0-9._\-]+)").unwrap());

fn file_entity(path: &Path, kind: &str, _engine: &str) -> EstateEntity {
    let name = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_uppercase();
    EstateEntity {
        id: entity_id(kind, &name),
        kind: kind.to_string(),
        name,
        properties: [(
            "file_name".to_string(),
            serde_json::json!(path.file_name().unwrap_or_default().to_string_lossy()),
        )]
        .into_iter()
        .collect(),
        source_files: vec![path.to_string_lossy().to_string()],
        line_count: 0,
    }
}

pub fn analyze_sql_for_estate(path: &Path) -> AdapterArtifacts {
    let p = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let content = std::fs::read_to_string(&p).unwrap_or_default();
    let line_count = content.lines().count();
    let mut art = AdapterArtifacts::new(&p, "sql", line_count);
    let script = file_entity(&p, "generic_asset", "sql");
    art.entities.push(script.clone());
    for cap in SQL_CREATE.captures_iter(&content) {
        let tbl = cap[1].to_uppercase();
        let tid = entity_id("table", &tbl);
        art.entities.push(EstateEntity {
            id: tid.clone(),
            kind: "table".into(),
            name: tbl,
            properties: Default::default(),
            source_files: vec![p.to_string_lossy().to_string()],
            line_count: 0,
        });
        art.edges
            .push(DependencyEdge::new(&script.id, &tid, "REFERENCES", &p));
    }
    for cap in SQL_TABLE.captures_iter(&content) {
        let tbl = cap[1].to_uppercase();
        if ["SET", "VALUES", "WHERE", "DUAL"].contains(&tbl.as_str()) {
            continue;
        }
        let tid = entity_id("table", &tbl);
        if !art.entities.iter().any(|e| e.id == tid) {
            art.entities.push(EstateEntity {
                id: tid.clone(),
                kind: "table".into(),
                name: tbl,
                properties: Default::default(),
                source_files: vec![],
                line_count: 0,
            });
        }
        art.edges
            .push(DependencyEdge::new(&script.id, &tid, "REFERENCES", &p));
    }
    for cap in SQL_INCLUDE.captures_iter(&content) {
        let iid = entity_id("sql_include", &cap[1].to_uppercase());
        art.entities.push(EstateEntity {
            id: iid.clone(),
            kind: "sql_include".into(),
            name: cap[1].to_uppercase(),
            properties: Default::default(),
            source_files: vec![],
            line_count: 0,
        });
        art.edges
            .push(DependencyEdge::new(&script.id, &iid, "SQL_INCLUDE", &p));
    }
    art
}

pub fn analyze_shell_for_estate(path: &Path) -> AdapterArtifacts {
    let p = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let content = std::fs::read_to_string(&p).unwrap_or_default();
    let line_count = content.lines().count();
    let ext = p
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let mut art = AdapterArtifacts::new(&p, "shell", line_count);
    art.is_entry_point = ext == "run" || ext == "sh";
    let script = file_entity(&p, "shell_script", "shell");
    art.entities.push(script.clone());
    for cap in SHELL_INV.captures_iter(&content) {
        let target = Path::new(&cap[1])
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .to_uppercase();
        let tid = entity_id("generic_asset", &target);
        art.edges
            .push(DependencyEdge::new(&script.id, &tid, "INVOKES", &p));
    }
    for cap in DSN_REF.captures_iter(&content) {
        let did = entity_id("dataset", &cap[1].to_uppercase());
        art.edges
            .push(DependencyEdge::new(&script.id, &did, "REFERENCES", &p));
    }
    art
}

pub fn analyze_python_for_estate(path: &Path) -> AdapterArtifacts {
    let p = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let content = std::fs::read_to_string(&p).unwrap_or_default();
    let line_count = content.lines().count();
    let mut art = AdapterArtifacts::new(&p, "python", line_count);
    let module = file_entity(&p, "python_module", "python");
    art.entities.push(module.clone());
    for line in content.lines() {
        if let Some(cap) = PY_IMPORT.captures(line) {
            let imp = cap[1].replace('.', "_").to_uppercase();
            let iid = entity_id("generic_asset", &imp);
            art.edges
                .push(DependencyEdge::new(&module.id, &iid, "IMPORTS", &p));
        }
    }
    art
}

pub fn analyze_config_for_estate(path: &Path) -> AdapterArtifacts {
    let p = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let content = std::fs::read_to_string(&p).unwrap_or_default();
    let line_count = content.lines().count();
    let mut art = AdapterArtifacts::new(&p, "config", line_count);
    let cfg = file_entity(&p, "config", "config");
    art.entities.push(cfg.clone());
    for line in content.lines() {
        if line.contains('=') || line.contains(':') {
            let parts: Vec<&str> = line.split(['=', ':']).collect();
            if parts.len() >= 2 {
                let ref_name = Path::new(parts[1].trim())
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_uppercase();
                if ref_name.len() >= 3 {
                    let rid = entity_id("generic_asset", &ref_name);
                    art.edges
                        .push(DependencyEdge::new(&cfg.id, &rid, "CONFIGURES", &p));
                }
            }
        }
    }
    art
}

pub fn analyze_script_for_estate(path: &Path) -> AdapterArtifacts {
    analyze_shell_for_estate(path)
}

pub fn analyze_generic_for_estate(path: &Path) -> AdapterArtifacts {
    let p = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let content = std::fs::read_to_string(&p).unwrap_or_default();
    if content.contains('\0') {
        let mut art = AdapterArtifacts::new(&p, "generic", 0);
        art.errors.push("binary file — skipped content scan".into());
        return art;
    }
    let line_count = content.lines().count();
    let mut art = AdapterArtifacts::new(&p, "generic", line_count);
    let asset = file_entity(&p, "generic_asset", "generic");
    art.entities.push(asset.clone());
    for cap in COPY_REF.captures_iter(&content) {
        let cid = entity_id("copybook", &cap[1].to_uppercase());
        art.edges
            .push(DependencyEdge::new(&asset.id, &cid, "REFERENCES", &p));
    }
    for cap in DSN_REF.captures_iter(&content) {
        let did = entity_id("dataset", &cap[1].to_uppercase());
        art.edges
            .push(DependencyEdge::new(&asset.id, &did, "REFERENCES", &p));
    }
    art
}
