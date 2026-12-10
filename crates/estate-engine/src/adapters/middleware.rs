//! Lightweight middleware adapters: IDCAMS/VSAM, BMS, DBD/PSB, MQ, CICS WEB, DB2 columns.

use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;

use reliq_workspace::{AdapterArtifacts, DependencyEdge, EstateEntity, entity_id};

static DEFINE_CLUSTER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)DEFINE\s+CLUSTER\s*\(\s*NAME\s*\(\s*([A-Z0-9.$#\-]+)\s*\)").unwrap()
});
static INDEXED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\bINDEXED\b").unwrap());
static KEYS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)KEYS\s*\(\s*(\d+)\s+(\d+)").unwrap());
static DFHMSD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b([A-Z0-9\-]+)\s+DFHMSD\b").unwrap());
static DFHMDI: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b([A-Z0-9\-]+)\s+DFHMDI\b").unwrap());
static DBD_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)DBD\s+NAME\s*=\s*([A-Z0-9\-]+)").unwrap());
static PSB_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)PCB\s+.*?DBDNAME\s*=\s*([A-Z0-9\-]+)").unwrap());
static SEGM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)SEGM\s+NAME\s*=\s*([A-Z0-9\-]+)").unwrap());
static MQ_QUEUE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)\b(?:MQPUT|MQGET|MQOPEN)\b[\s\S]{0,120}?(?:OBJECTSTRING|MQOD|QUEUE)\s*(?:IS|=|\()\s*['"]?([A-Z0-9._/$]+)['"]?"#).unwrap()
});
static MQ_SIMPLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)\b(?:MQPUT|MQGET|MQOPEN)\s*\(\s*['"]([A-Z0-9._/$]+)['"]"#).unwrap()
});
static CICS_WEB: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)EXEC\s+CICS\s+WEB\b[\s\S]{0,200}?(?:URIMAP|HOST|PATH)\s*\(\s*['"]?([^'")\s]+)['"]?\s*\)"#).unwrap()
});
static URIMAP: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)URIMAP\s*\(\s*['"]?([A-Z0-9\-_/]+)['"]?\s*\)"#).unwrap());
static SQL_SELECT_COLS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)EXEC\s+SQL\s+SELECT\s+([A-Z0-9_,\s.]+?)\s+FROM\s+([A-Z0-9_$#.]+)").unwrap()
});

fn push_entity(art: &mut AdapterArtifacts, kind: &str, name: &str, path: &Path) -> String {
    let id = entity_id(kind, name);
    if !art.entities.iter().any(|e| e.id == id) {
        art.entities.push(EstateEntity {
            id: id.clone(),
            kind: kind.to_string(),
            name: name.to_uppercase(),
            properties: Default::default(),
            source_files: vec![path.to_string_lossy().to_string()],
            line_count: 0,
        });
    }
    id
}

/// IDCAMS / VSAM DEFINE CLUSTER from .jcl / .idcams text.
pub fn analyze_idcams_for_estate(path: &Path, content: &str) -> AdapterArtifacts {
    let p = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let line_count = content.lines().count();
    let mut art = AdapterArtifacts::new(&p, "idcams", line_count);
    for cap in DEFINE_CLUSTER.captures_iter(content) {
        let name = cap[1].to_uppercase();
        let id = push_entity(&mut art, "vsam_cluster", &name, &p);
        let mut props = std::collections::HashMap::new();
        props.insert(
            "indexed".into(),
            serde_json::json!(INDEXED.is_match(content)),
        );
        if let Some(k) = KEYS.captures(content) {
            props.insert("key_length".into(), serde_json::json!(&k[1]));
            props.insert("key_offset".into(), serde_json::json!(&k[2]));
        }
        if let Some(ent) = art.entities.iter_mut().find(|e| e.id == id) {
            ent.properties.extend(props);
        }
        let ds_id = push_entity(&mut art, "dataset", &name, &p);
        art.edges
            .push(DependencyEdge::new(&id, &ds_id, "DEFINES", &p));
    }
    art
}

/// BMS mapset / map names from .bms.
pub fn analyze_bms_for_estate(path: &Path) -> AdapterArtifacts {
    let p = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let content = std::fs::read_to_string(&p).unwrap_or_default();
    let line_count = content.lines().count();
    let mut art = AdapterArtifacts::new(&p, "bms", line_count);
    for cap in DFHMSD.captures_iter(&content) {
        push_entity(&mut art, "cics_map", &cap[1].to_uppercase(), &p);
    }
    for cap in DFHMDI.captures_iter(&content) {
        push_entity(&mut art, "cics_map", &cap[1].to_uppercase(), &p);
    }
    art
}

/// IMS DBD / PSB / SEGM from .dbd / .psb.
pub fn analyze_ims_for_estate(path: &Path) -> AdapterArtifacts {
    let p = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let content = std::fs::read_to_string(&p).unwrap_or_default();
    let line_count = content.lines().count();
    let ext = p
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let mut art = AdapterArtifacts::new(&p, "ims", line_count);

    if ext == "dbd" || DBD_NAME.is_match(&content) {
        for cap in DBD_NAME.captures_iter(&content) {
            let dbd = push_entity(&mut art, "ims_dbd", &cap[1].to_uppercase(), &p);
            for seg in SEGM.captures_iter(&content) {
                let sid = push_entity(&mut art, "ims_segment", &seg[1].to_uppercase(), &p);
                art.edges
                    .push(DependencyEdge::new(&dbd, &sid, "CONTAINS", &p));
            }
        }
    }
    if ext == "psb" || content.to_uppercase().contains("PCB") {
        let psb_name = p
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("PSB")
            .to_uppercase();
        let psb = push_entity(&mut art, "ims_psb", &psb_name, &p);
        for cap in PSB_NAME.captures_iter(&content) {
            let dbd = push_entity(&mut art, "ims_dbd", &cap[1].to_uppercase(), &p);
            art.edges
                .push(DependencyEdge::new(&psb, &dbd, "REFERENCES", &p));
        }
        for seg in SEGM.captures_iter(&content) {
            push_entity(&mut art, "ims_segment", &seg[1].to_uppercase(), &p);
        }
    }
    art
}

/// MQ queue names from COBOL (or any) text.
pub fn analyze_mq_in_content(
    art: &mut AdapterArtifacts,
    path: &Path,
    content: &str,
    from_id: &str,
) {
    let mut queues = std::collections::HashSet::new();
    for cap in MQ_QUEUE.captures_iter(content) {
        queues.insert(cap[1].to_uppercase());
    }
    for cap in MQ_SIMPLE.captures_iter(content) {
        queues.insert(cap[1].to_uppercase());
    }
    for q in queues {
        let qid = push_entity(art, "mq_queue", &q, path);
        let upper = content.to_uppercase();
        let rel = if upper.contains("MQPUT") {
            "SENDS_TO_QUEUE"
        } else if upper.contains("MQGET") {
            "READS_FROM_QUEUE"
        } else {
            "REFERENCES"
        };
        // Prefer specific op near queue name
        let q_pat = q.as_str();
        let rel = if let Some(idx) = content.to_uppercase().find(q_pat) {
            let window = &content[idx.saturating_sub(80)..idx];
            let w = window.to_uppercase();
            if w.contains("MQPUT") {
                "SENDS_TO_QUEUE"
            } else if w.contains("MQGET") {
                "READS_FROM_QUEUE"
            } else if w.contains("MQOPEN") {
                "REFERENCES"
            } else {
                rel
            }
        } else {
            rel
        };
        art.edges
            .push(DependencyEdge::new(from_id, &qid, rel, path));
    }
}

/// CICS WEB / URIMAP → rest_endpoint.
pub fn analyze_cics_web_in_content(
    art: &mut AdapterArtifacts,
    path: &Path,
    content: &str,
    from_id: &str,
) {
    let mut endpoints = std::collections::HashSet::new();
    for cap in CICS_WEB.captures_iter(content) {
        endpoints.insert(cap[1].to_uppercase());
    }
    for cap in URIMAP.captures_iter(content) {
        endpoints.insert(cap[1].to_uppercase());
    }
    for ep in endpoints {
        let eid = push_entity(art, "rest_endpoint", &ep, path);
        art.edges
            .push(DependencyEdge::new(from_id, &eid, "EXPOSES", path));
    }
}

/// EXEC SQL SELECT col FROM table → column entities linked to tables.
pub fn analyze_db2_columns_in_content(
    art: &mut AdapterArtifacts,
    path: &Path,
    content: &str,
    from_id: &str,
) {
    for cap in SQL_SELECT_COLS.captures_iter(content) {
        let cols_raw = &cap[1];
        let table = cap[2].to_uppercase();
        if table == "DUAL" {
            continue;
        }
        let tid = push_entity(art, "table", &table, path);
        art.edges
            .push(DependencyEdge::new(from_id, &tid, "READS_TABLE", path));
        for col in cols_raw.split(',') {
            let col = col.trim().to_uppercase();
            if col.is_empty() || col == "*" || col.starts_with(':') {
                continue;
            }
            let col_name = col.rsplit('.').next().unwrap_or(&col);
            if col_name.len() < 2 {
                continue;
            }
            let cid = entity_id("column", &format!("{table}.{col_name}"));
            if !art.entities.iter().any(|e| e.id == cid) {
                art.entities.push(EstateEntity {
                    id: cid.clone(),
                    kind: "column".into(),
                    name: format!("{table}.{col_name}"),
                    properties: [("table".into(), serde_json::json!(table))]
                        .into_iter()
                        .collect(),
                    source_files: vec![path.to_string_lossy().to_string()],
                    line_count: 0,
                });
            }
            art.edges
                .push(DependencyEdge::new(&tid, &cid, "HAS_COLUMN", path));
            art.edges
                .push(DependencyEdge::new(from_id, &cid, "READS_COLUMN", path));
        }
    }
}

/// CICS CSD-ish resource names from .csd text.
pub fn analyze_csd_for_estate(path: &Path) -> AdapterArtifacts {
    let p = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let content = std::fs::read_to_string(&p).unwrap_or_default();
    let line_count = content.lines().count();
    let mut art = AdapterArtifacts::new(&p, "csd", line_count);
    static CSD_PROG: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)DEFINE\s+PROGRAM\s*\(\s*([A-Z0-9\-]+)").unwrap());
    static CSD_TRAN: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)DEFINE\s+TRANSACTION\s*\(\s*([A-Z0-9\-]+)").unwrap());
    for cap in CSD_PROG.captures_iter(&content) {
        let pid = push_entity(&mut art, "program", &cap[1].to_uppercase(), &p);
        let _ = pid;
    }
    for cap in CSD_TRAN.captures_iter(&content) {
        push_entity(&mut art, "cics_transaction", &cap[1].to_uppercase(), &p);
    }
    analyze_cics_web_in_content(
        &mut art,
        &p,
        &content,
        &entity_id(
            "config",
            &p.file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("CSD")
                .to_uppercase(),
        ),
    );
    art
}

/// Enrich COBOL/JCL artifacts with MQ / CICS WEB / DB2 column heuristics.
pub fn enrich_cobol_middleware(art: &mut AdapterArtifacts, path: &Path, content: &str) {
    let from_id = art
        .entities
        .iter()
        .find(|e| e.kind == "program")
        .map(|e| e.id.clone())
        .unwrap_or_else(|| {
            let name = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("PROG")
                .to_uppercase();
            push_entity(art, "program", &name, path)
        });
    analyze_mq_in_content(art, path, content, &from_id);
    analyze_cics_web_in_content(art, path, content, &from_id);
    analyze_db2_columns_in_content(art, path, content, &from_id);
}
