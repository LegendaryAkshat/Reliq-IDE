use std::collections::HashMap;
use std::path::{Path, PathBuf};

use chrono::Utc;
use reliq_config::hardware_limits;
use reliq_workspace::{
    DependencyEdge, EstateEntity, EstateSnapshot, FileEntry, FileRecord, IndexResult, UserFeedback,
};
use rusqlite::{Connection, params};
use serde_json::{Value, json};

use crate::fingerprint::{file_sig, index_fingerprint};

const SCHEMA_VERSION: i32 = 1;

#[derive(Debug, Clone)]
pub struct ViewerCacheHit {
    pub layout: Option<Value>,
    pub summary_html: String,
    pub panels: Value,
    pub related: Value,
}

/// One row for [`CacheDb::put_file_analyses`] batch writes.
#[derive(Debug, Clone)]
pub struct FileAnalysisWrite {
    pub path: PathBuf,
    pub engine: String,
    pub line_count: usize,
    pub is_entry_point: bool,
    pub errors: Vec<String>,
    pub entities: Vec<Value>,
    pub edges: Vec<Value>,
    pub payload: Option<Value>,
}

const SCHEMA_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS meta (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS indexed_files (
    relative_path TEXT PRIMARY KEY,
    name TEXT,
    extension TEXT,
    size_bytes INTEGER,
    modified_ts REAL,
    source_root TEXT
);
CREATE TABLE IF NOT EXISTS file_analysis (
    file_path TEXT PRIMARY KEY,
    engine TEXT,
    mtime REAL,
    size_bytes INTEGER,
    line_count INTEGER DEFAULT 0,
    analyzed_at TEXT,
    is_entry_point INTEGER DEFAULT 0,
    errors_json TEXT,
    entities_json TEXT,
    edges_json TEXT,
    payload_json TEXT
);
CREATE TABLE IF NOT EXISTS estate_entities (
    id TEXT PRIMARY KEY,
    kind TEXT,
    name TEXT,
    properties_json TEXT,
    source_files_json TEXT,
    line_count INTEGER DEFAULT 0
);
CREATE TABLE IF NOT EXISTS estate_edges (
    rowid INTEGER PRIMARY KEY AUTOINCREMENT,
    from_id TEXT NOT NULL,
    to_id TEXT NOT NULL,
    rel_type TEXT NOT NULL,
    source_file TEXT DEFAULT '',
    line INTEGER,
    properties_json TEXT,
    user_asserted INTEGER DEFAULT 0
);
CREATE UNIQUE INDEX IF NOT EXISTS idx_estate_edge
    ON estate_edges(from_id, to_id, rel_type, source_file);
CREATE TABLE IF NOT EXISTS estate_files (
    path TEXT PRIMARY KEY,
    extension TEXT,
    engine TEXT,
    line_count INTEGER,
    byte_size INTEGER,
    is_entry_point INTEGER,
    analyzed INTEGER,
    errors_json TEXT
);
CREATE TABLE IF NOT EXISTS estate_feedback (
    id TEXT PRIMARY KEY,
    action TEXT,
    payload_json TEXT,
    created_at TEXT,
    note TEXT
);
CREATE TABLE IF NOT EXISTS estate_stats (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    stats_json TEXT,
    built_at TEXT,
    index_fingerprint TEXT
);
CREATE TABLE IF NOT EXISTS vector_chunks (
    id TEXT PRIMARY KEY,
    text TEXT,
    metadata_json TEXT,
    embedding BLOB
);
CREATE TABLE IF NOT EXISTS vector_meta (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    model TEXT,
    built_at TEXT,
    chunk_count INTEGER,
    index_fingerprint TEXT
);
CREATE TABLE IF NOT EXISTS viewer_cache (
    file_path TEXT PRIMARY KEY,
    engine TEXT,
    mtime REAL,
    size_bytes INTEGER,
    layout_json TEXT,
    summary_html TEXT,
    panels_json TEXT,
    related_json TEXT,
    cached_at TEXT
);
CREATE TABLE IF NOT EXISTS jcl_estate_cache (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    summaries_json TEXT,
    errors_json TEXT,
    built_at TEXT,
    index_fingerprint TEXT
);
CREATE TABLE IF NOT EXISTS investigations (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    query TEXT NOT NULL DEFAULT '',
    narrative TEXT NOT NULL DEFAULT '',
    messages_json TEXT NOT NULL DEFAULT '[]',
    sources_json TEXT NOT NULL DEFAULT '[]',
    answer_blocks_json TEXT NOT NULL DEFAULT '[]',
    unverifiable_claims_json TEXT NOT NULL DEFAULT '[]',
    evidence_count INTEGER DEFAULT 0,
    agent_artifacts_json TEXT NOT NULL DEFAULT '[]',
    fingerprint TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_investigations_updated
    ON investigations(updated_at DESC);
"#;

/// Persisted investigation dossier (Zero-Gap P0).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct InvestigationRecord {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub query: String,
    #[serde(default)]
    pub narrative: String,
    #[serde(default)]
    pub messages: Value,
    #[serde(default)]
    pub sources: Value,
    #[serde(default)]
    pub answer_blocks: Value,
    #[serde(default)]
    pub unverifiable_claims: Value,
    #[serde(default)]
    pub evidence_count: i64,
    #[serde(default)]
    pub agent_artifacts: Value,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub updated_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fingerprint: Option<String>,
}

pub struct CacheDb {
    root: PathBuf,
    path: PathBuf,
}

fn apply_pragmas(conn: &Connection) {
    let limits = hardware_limits();
    let sql = format!(
        "PRAGMA journal_mode=WAL;
         PRAGMA synchronous=NORMAL;
         PRAGMA temp_store=MEMORY;
         PRAGMA cache_size={};
         PRAGMA mmap_size={};",
        limits.sqlite_cache_size_kb, limits.sqlite_mmap_bytes
    );
    let _ = conn.execute_batch(&sql);
}

impl CacheDb {
    pub fn new(root: &Path) -> Self {
        let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
        let path = reliq_config::project_data_dir(&root).join("cache.db");
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let db = Self { root, path };
        db.init_schema();
        db
    }

    fn conn(&self) -> rusqlite::Result<Connection> {
        let c = Connection::open(&self.path)?;
        apply_pragmas(&c);
        Ok(c)
    }

    fn init_schema(&self) {
        if let Ok(conn) = self.conn() {
            let _ = conn.execute_batch(SCHEMA_SQL);
            let _ = conn.execute(
                "INSERT OR IGNORE INTO meta(key, value) VALUES('schema_version', ?1)",
                params![SCHEMA_VERSION.to_string()],
            );
        }
    }

    pub fn get_meta(&self, key: &str) -> Option<String> {
        let conn = self.conn().ok()?;
        conn.query_row("SELECT value FROM meta WHERE key=?1", params![key], |row| {
            row.get(0)
        })
        .ok()
    }

    fn set_meta(&self, conn: &Connection, key: &str, value: &str) {
        let _ = conn.execute(
            "INSERT INTO meta(key,value) VALUES(?,?) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![key, value],
        );
    }

    pub fn save_index(&self, result: &IndexResult, ignore_dirs: Option<&[String]>) {
        let fp = index_fingerprint(result, ignore_dirs);
        let Ok(conn) = self.conn() else { return };
        let _ = conn.execute_batch("BEGIN IMMEDIATE");
        let _ = conn.execute("DELETE FROM indexed_files", []);
        for e in &result.files {
            let _ = conn.execute(
                "INSERT INTO indexed_files(relative_path,name,extension,size_bytes,modified_ts,source_root) VALUES(?,?,?,?,?,?)",
                params![
                    e.relative_path,
                    e.name,
                    e.extension,
                    e.size_bytes as i64,
                    e.modified_ts,
                    result.root,
                ],
            );
        }
        self.set_meta(&conn, "index_root", &result.root);
        self.set_meta(
            &conn,
            "index_ignore",
            &serde_json::to_string(&ignore_dirs.unwrap_or(&[])).unwrap_or_else(|_| "[]".into()),
        );
        self.set_meta(&conn, "index_fingerprint", &fp);
        self.set_meta(
            &conn,
            "index_scan_seconds",
            &result.scan_seconds.to_string(),
        );
        self.set_meta(
            &conn,
            "index_skipped_dirs",
            &result.skipped_dirs.to_string(),
        );
        self.set_meta(&conn, "index_saved_at", &Utc::now().to_rfc3339());
        let _ = conn.execute_batch("COMMIT");
    }

    pub fn load_index(&self, ignore_dirs: Option<&[String]>) -> Option<IndexResult> {
        let stored_ignore: Vec<String> =
            serde_json::from_str(&self.get_meta("index_ignore")?).ok()?;
        let mut want: Vec<String> = ignore_dirs.unwrap_or(&[]).to_vec();
        want.sort();
        let mut have = stored_ignore;
        have.sort();
        if want != have {
            return None;
        }
        let root = self.get_meta("index_root")?;
        if !Path::new(&root).is_dir() {
            return None;
        }
        let conn = self.conn().ok()?;
        let mut stmt = conn.prepare("SELECT * FROM indexed_files").ok()?;
        let rows = stmt
            .query_map([], |row| {
                Ok(FileEntry {
                    name: row.get(1)?,
                    relative_path: row.get(0)?,
                    extension: row.get(2)?,
                    size_bytes: row.get::<_, i64>(3)? as u64,
                    modified_ts: row.get(4)?,
                })
            })
            .ok()?;
        let mut files = Vec::new();
        let mut by_extension: HashMap<String, Vec<FileEntry>> = HashMap::new();
        for row in rows.flatten() {
            by_extension
                .entry(row.extension.clone())
                .or_default()
                .push(row.clone());
            files.push(row);
        }
        if files.is_empty() {
            return None;
        }
        Some(IndexResult {
            root,
            files,
            by_extension,
            scan_seconds: self
                .get_meta("index_scan_seconds")
                .and_then(|s| s.parse().ok())
                .unwrap_or(0.0),
            skipped_dirs: self
                .get_meta("index_skipped_dirs")
                .and_then(|s| s.parse().ok())
                .unwrap_or(0),
        })
    }

    pub fn validate_index(&self, result: &IndexResult) -> bool {
        self.validate_index_fast(result, usize::MAX)
    }

    /// Sample-based validation for large indexes — avoids stat-ing every file on low-end disks.
    pub fn validate_index_fast(&self, result: &IndexResult, max_checks: usize) -> bool {
        let root = Path::new(&result.root);
        let n = result.files.len();
        if n == 0 {
            return false;
        }
        if n <= max_checks {
            return self.validate_index_entries(root, &result.files);
        }
        let step = (n / max_checks).max(1);
        for (i, entry) in result.files.iter().enumerate() {
            if i % step != 0 && i != n - 1 {
                continue;
            }
            if !self.validate_entry(root, entry) {
                return false;
            }
        }
        true
    }

    pub fn index_fingerprint_matches(
        &self,
        result: &IndexResult,
        ignore_dirs: Option<&[String]>,
    ) -> bool {
        let stored = self.get_meta("index_fingerprint");
        let current = index_fingerprint(result, ignore_dirs);
        stored.as_deref() == Some(current.as_str())
    }

    fn validate_index_entries(&self, root: &Path, entries: &[FileEntry]) -> bool {
        entries.iter().all(|entry| self.validate_entry(root, entry))
    }

    fn validate_entry(&self, root: &Path, entry: &FileEntry) -> bool {
        let p = root.join(&entry.relative_path);
        if !p.is_file() {
            return false;
        }
        let Ok((mtime, size)) = file_sig(&p) else {
            return false;
        };
        mtime == entry.modified_ts && size == entry.size_bytes
    }

    pub fn get_file_analysis(&self, path: &Path) -> Option<Value> {
        let path = path.canonicalize().ok()?;
        let (mtime, size) = file_sig(&path).ok()?;
        let conn = self.conn().ok()?;
        let row: (
            String,
            i64,
            i64,
            String,
            String,
            String,
            Option<String>,
            f64,
            i64,
        ) = conn
            .query_row(
                "SELECT engine,line_count,is_entry_point,errors_json,entities_json,edges_json,payload_json,mtime,size_bytes FROM file_analysis WHERE file_path=?1",
                params![path.to_string_lossy().to_string()],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                        row.get(6)?,
                        row.get(7)?,
                        row.get(8)?,
                    ))
                },
            )
            .ok()?;
        if (row.7 - mtime).abs() > f64::EPSILON || row.8 as u64 != size {
            return None;
        }
        Some(json!({
            "engine": row.0,
            "line_count": row.1,
            "is_entry_point": row.2 != 0,
            "errors": serde_json::from_str::<Value>(&row.3).unwrap_or(json!([])),
            "entities": serde_json::from_str::<Value>(&row.4).unwrap_or(json!([])),
            "edges": serde_json::from_str::<Value>(&row.5).unwrap_or(json!([])),
            "payload": row.6.as_ref().and_then(|s| serde_json::from_str::<Value>(s).ok()),
        }))
    }

    pub fn put_file_analysis(
        &self,
        path: &Path,
        engine: &str,
        line_count: usize,
        is_entry_point: bool,
        errors: &[String],
        entities: &[Value],
        edges: &[Value],
        payload: Option<&Value>,
    ) {
        self.put_file_analyses(&[FileAnalysisWrite {
            path: path.to_path_buf(),
            engine: engine.to_string(),
            line_count,
            is_entry_point,
            errors: errors.to_vec(),
            entities: entities.to_vec(),
            edges: edges.to_vec(),
            payload: payload.cloned(),
        }]);
    }

    /// Batch-write file analysis rows in a single SQLite transaction.
    pub fn put_file_analyses(&self, items: &[FileAnalysisWrite]) {
        if items.is_empty() {
            return;
        }
        let Ok(mut conn) = self.conn() else {
            return;
        };
        let Ok(tx) = conn.transaction() else {
            return;
        };
        for item in items {
            let path = item
                .path
                .canonicalize()
                .unwrap_or_else(|_| item.path.clone());
            let Ok((mtime, size)) = file_sig(&path) else {
                continue;
            };
            let _ = tx.execute(
                r#"INSERT INTO file_analysis(
                    file_path, engine, mtime, size_bytes, line_count, analyzed_at,
                    is_entry_point, errors_json, entities_json, edges_json, payload_json
                ) VALUES(?,?,?,?,?,?,?,?,?,?,?)
                ON CONFLICT(file_path) DO UPDATE SET
                    engine=excluded.engine, mtime=excluded.mtime, size_bytes=excluded.size_bytes,
                    line_count=excluded.line_count, analyzed_at=excluded.analyzed_at,
                    is_entry_point=excluded.is_entry_point, errors_json=excluded.errors_json,
                    entities_json=excluded.entities_json, edges_json=excluded.edges_json,
                    payload_json=excluded.payload_json"#,
                params![
                    path.to_string_lossy().to_string(),
                    item.engine,
                    mtime,
                    size as i64,
                    item.line_count as i64,
                    Utc::now().to_rfc3339(),
                    item.is_entry_point as i32,
                    serde_json::to_string(&item.errors).unwrap_or_else(|_| "[]".into()),
                    serde_json::to_string(&item.entities).unwrap_or_else(|_| "[]".into()),
                    serde_json::to_string(&item.edges).unwrap_or_else(|_| "[]".into()),
                    item.payload
                        .as_ref()
                        .map(|p| serde_json::to_string(p).unwrap_or_default()),
                ],
            );
        }
        let _ = tx.commit();
    }

    pub fn save_estate(&self, snapshot: &EstateSnapshot, index_fp: &str) {
        let Ok(conn) = self.conn() else { return };
        let _ = conn.execute("DELETE FROM estate_entities", []);
        let _ = conn.execute("DELETE FROM estate_edges", []);
        let _ = conn.execute("DELETE FROM estate_files", []);
        let _ = conn.execute("DELETE FROM estate_feedback", []);
        for e in snapshot.entities.values() {
            let _ = conn.execute(
                "INSERT INTO estate_entities(id,kind,name,properties_json,source_files_json,line_count) VALUES(?,?,?,?,?,?)",
                params![
                    e.id,
                    e.kind,
                    e.name,
                    serde_json::to_string(&e.properties).unwrap_or_else(|_| "{}".into()),
                    serde_json::to_string(&e.source_files).unwrap_or_else(|_| "[]".into()),
                    e.line_count as i64,
                ],
            );
        }
        for e in &snapshot.edges {
            let _ = conn.execute(
                "INSERT OR REPLACE INTO estate_edges(from_id,to_id,rel_type,source_file,line,properties_json,user_asserted) VALUES(?,?,?,?,?,?,?)",
                params![
                    e.from_id,
                    e.to_id,
                    e.rel_type,
                    e.source_file,
                    e.line.map(|n| n as i64),
                    serde_json::to_string(&e.properties).unwrap_or_else(|_| "{}".into()),
                    e.user_asserted as i32,
                ],
            );
        }
        for f in snapshot.files.values() {
            let _ = conn.execute(
                "INSERT INTO estate_files(path,extension,engine,line_count,byte_size,is_entry_point,analyzed,errors_json) VALUES(?,?,?,?,?,?,?,?)",
                params![
                    f.path,
                    f.extension,
                    f.engine,
                    f.line_count as i64,
                    f.byte_size as i64,
                    f.is_entry_point as i32,
                    f.analyzed as i32,
                    serde_json::to_string(&f.errors).unwrap_or_else(|_| "[]".into()),
                ],
            );
        }
        for fb in &snapshot.feedback {
            let _ = conn.execute(
                "INSERT INTO estate_feedback(id,action,payload_json,created_at,note) VALUES(?,?,?,?,?)",
                params![
                    fb.id,
                    fb.action,
                    serde_json::to_string(&fb.payload).unwrap_or_else(|_| "{}".into()),
                    fb.created_at,
                    fb.note,
                ],
            );
        }
        let built_at = if snapshot.built_at.is_empty() {
            Utc::now().to_rfc3339()
        } else {
            snapshot.built_at.clone()
        };
        let _ = conn.execute(
            "INSERT INTO estate_stats(id,stats_json,built_at,index_fingerprint) VALUES(1,?,?,?)
             ON CONFLICT(id) DO UPDATE SET stats_json=excluded.stats_json, built_at=excluded.built_at, index_fingerprint=excluded.index_fingerprint",
            params![
                serde_json::to_string(&snapshot.stats).unwrap_or_else(|_| "{}".into()),
                built_at,
                index_fp,
            ],
        );
        self.set_meta(&conn, "estate_index_fingerprint", index_fp);
        self.set_meta(&conn, "estate_root", &snapshot.root);
    }

    pub fn load_estate(&self, index_fp: Option<&str>) -> Option<EstateSnapshot> {
        if let Some(fp) = index_fp
            && self.get_meta("estate_index_fingerprint")?.as_str() != fp
        {
            return None;
        }
        let root = self.get_meta("estate_root")?;
        let conn = self.conn().ok()?;
        let mut entities = HashMap::new();
        let mut ent_stmt = conn.prepare("SELECT * FROM estate_entities").ok()?;
        let ent_rows = ent_stmt
            .query_map([], |row| {
                Ok(EstateEntity {
                    id: row.get(0)?,
                    kind: row.get(1)?,
                    name: row.get(2)?,
                    properties: serde_json::from_str(&row.get::<_, String>(3)?).unwrap_or_default(),
                    source_files: serde_json::from_str(&row.get::<_, String>(4)?)
                        .unwrap_or_default(),
                    line_count: row.get::<_, i64>(5)? as usize,
                })
            })
            .ok()?;
        for ent in ent_rows.flatten() {
            entities.insert(ent.id.clone(), ent);
        }
        if entities.is_empty() {
            return None;
        }
        let mut edges = Vec::new();
        let mut edge_stmt = conn.prepare("SELECT * FROM estate_edges").ok()?;
        let edge_rows = edge_stmt
            .query_map([], |row| {
                Ok(DependencyEdge {
                    from_id: row.get(1)?,
                    to_id: row.get(2)?,
                    rel_type: row.get(3)?,
                    source_file: row.get::<_, String>(4).unwrap_or_default(),
                    line: row.get::<_, Option<i64>>(5)?.map(|n| n as usize),
                    properties: serde_json::from_str(
                        &row.get::<_, String>(6).unwrap_or_else(|_| "{}".into()),
                    )
                    .unwrap_or_default(),
                    user_asserted: row.get::<_, i64>(7).unwrap_or(0) != 0,
                })
            })
            .ok()?;
        for e in edge_rows.flatten() {
            edges.push(e);
        }
        let mut files = HashMap::new();
        let mut file_stmt = conn.prepare("SELECT * FROM estate_files").ok()?;
        let file_rows = file_stmt
            .query_map([], |row| {
                let path: String = row.get(0)?;
                Ok((
                    path.clone(),
                    FileRecord {
                        path,
                        extension: row.get(1)?,
                        engine: row.get(2)?,
                        line_count: row.get::<_, i64>(3)? as usize,
                        byte_size: row.get::<_, i64>(4)? as usize,
                        is_entry_point: row.get::<_, i64>(5)? != 0,
                        analyzed: row.get::<_, i64>(6)? != 0,
                        errors: serde_json::from_str(
                            &row.get::<_, String>(7).unwrap_or_else(|_| "[]".into()),
                        )
                        .unwrap_or_default(),
                        parse_warnings: Vec::new(),
                    },
                ))
            })
            .ok()?;
        for (k, v) in file_rows.flatten() {
            files.insert(k, v);
        }
        // Recover parse_warnings from entity properties when estate_files has none.
        for ent in entities.values() {
            let Some(warnings) = ent
                .properties
                .get("parse_warnings")
                .and_then(|v| v.as_array())
            else {
                continue;
            };
            let warnings: Vec<String> = warnings
                .iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect();
            if warnings.is_empty() {
                continue;
            }
            for sf in &ent.source_files {
                if let Some(rec) = files.get_mut(sf)
                    && rec.parse_warnings.is_empty()
                {
                    rec.parse_warnings = warnings.clone();
                }
            }
        }
        let mut feedback = Vec::new();
        let mut fb_stmt = conn.prepare("SELECT * FROM estate_feedback").ok()?;
        let fb_rows = fb_stmt
            .query_map([], |row| {
                Ok(UserFeedback {
                    id: row.get(0)?,
                    action: row.get(1)?,
                    payload: serde_json::from_str(&row.get::<_, String>(2)?).unwrap_or_default(),
                    created_at: row.get(3)?,
                    note: row.get::<_, String>(4).unwrap_or_default(),
                })
            })
            .ok()?;
        for fb in fb_rows.flatten() {
            feedback.push(fb);
        }
        let stats_row: Option<(String, String)> = conn
            .query_row(
                "SELECT stats_json,built_at FROM estate_stats WHERE id=1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .ok();
        let stats = stats_row
            .as_ref()
            .and_then(|(s, _)| serde_json::from_str(s).ok())
            .unwrap_or_default();
        let built_at = stats_row.map(|(_, b)| b).unwrap_or_default();
        let mut snap = EstateSnapshot {
            root,
            entities,
            edges,
            files,
            feedback,
            stats,
            built_at,
            adjacency_out: HashMap::new(),
            adjacency_in: HashMap::new(),
        };
        snap.rebuild_adjacency();
        Some(snap)
    }

    pub fn clear_estate(&self) {
        if let Ok(conn) = self.conn() {
            let _ = conn.execute("DELETE FROM estate_entities", []);
            let _ = conn.execute("DELETE FROM estate_edges", []);
            let _ = conn.execute("DELETE FROM estate_files", []);
            let _ = conn.execute("DELETE FROM estate_feedback", []);
            let _ = conn.execute("DELETE FROM estate_stats", []);
            let _ = conn.execute("DELETE FROM file_analysis", []);
            self.set_meta(&conn, "estate_index_fingerprint", "");
        }
    }

    pub fn save_vector_index(
        &self,
        chunks: &[Value],
        embeddings: &[Vec<f32>],
        model: &str,
        index_fp: &str,
    ) {
        let mut conn = match self.conn() {
            Ok(c) => c,
            Err(_) => return,
        };
        let tx = match conn.transaction() {
            Ok(t) => t,
            Err(_) => return,
        };
        let _ = tx.execute("DELETE FROM vector_chunks", []);
        {
            let mut stmt = match tx.prepare(
                "INSERT INTO vector_chunks(id,text,metadata_json,embedding) VALUES(?,?,?,?)",
            ) {
                Ok(s) => s,
                Err(_) => return,
            };
            for (i, ch) in chunks.iter().enumerate() {
                let emb = embeddings.get(i);
                let blob: Vec<u8> = if let Some(emb) = emb {
                    let mut b = Vec::with_capacity(emb.len() * 4);
                    for f in emb {
                        b.extend_from_slice(&f.to_le_bytes());
                    }
                    b
                } else {
                    Vec::new()
                };
                let _ = stmt.execute(params![
                    ch.get("id").and_then(|v| v.as_str()).unwrap_or(""),
                    ch.get("text").and_then(|v| v.as_str()).unwrap_or(""),
                    serde_json::to_string(&ch.get("metadata").unwrap_or(&json!({})))
                        .unwrap_or_else(|_| "{}".into()),
                    blob,
                ]);
            }
        }
        let _ = tx.execute(
            "INSERT INTO vector_meta(id,model,built_at,chunk_count,index_fingerprint) VALUES(1,?,?,?,?)
             ON CONFLICT(id) DO UPDATE SET model=excluded.model, built_at=excluded.built_at, chunk_count=excluded.chunk_count, index_fingerprint=excluded.index_fingerprint",
            params![model, Utc::now().to_rfc3339(), chunks.len() as i64, index_fp],
        );
        let _ = tx.commit();
    }

    pub fn load_vector_index(
        &self,
        index_fp: Option<&str>,
    ) -> Option<(Vec<Value>, Vec<Vec<f32>>, String)> {
        let conn = self.conn().ok()?;
        let meta: (String, String, i64, String) = conn
            .query_row(
                "SELECT model,built_at,chunk_count,index_fingerprint FROM vector_meta WHERE id=1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .ok()?;
        if let Some(fp) = index_fp
            && meta.3 != fp
        {
            return None;
        }
        let mut chunks = Vec::new();
        let mut embeddings = Vec::new();
        let mut stmt = conn
            .prepare("SELECT id,text,metadata_json,embedding FROM vector_chunks")
            .ok()?;
        let rows = stmt
            .query_map([], |row| {
                let blob: Vec<u8> = row.get(3)?;
                let n = blob.len() / 4;
                let mut emb = Vec::with_capacity(n);
                for i in 0..n {
                    let start = i * 4;
                    let bytes: [u8; 4] = blob[start..start + 4].try_into().unwrap();
                    emb.push(f32::from_le_bytes(bytes));
                }
                Ok((
                    json!({
                        "id": row.get::<_, String>(0)?,
                        "text": row.get::<_, String>(1)?,
                        "metadata": serde_json::from_str::<Value>(&row.get::<_, String>(2)?).unwrap_or(json!({})),
                    }),
                    emb,
                ))
            })
            .ok()?;
        for row in rows.flatten() {
            chunks.push(row.0);
            embeddings.push(row.1);
        }
        if chunks.is_empty() {
            return None;
        }
        Some((chunks, embeddings, meta.0))
    }

    // ── Viewer cache (COBOL / JCL flowcharts) ───────────────────────────────

    pub fn get_viewer_cache(&self, path: &Path, engine: &str) -> Option<ViewerCacheHit> {
        let path = path.canonicalize().ok()?;
        let (mtime, size) = file_sig(&path).ok()?;
        let conn = self.conn().ok()?;
        let row: (String, f64, i64, Option<String>, String, String, String) = conn
            .query_row(
                "SELECT engine, mtime, size_bytes, layout_json, summary_html, panels_json, related_json FROM viewer_cache WHERE file_path=?1",
                params![path.to_string_lossy().to_string()],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                        row.get(6)?,
                    ))
                },
            )
            .ok()?;
        if row.0 != engine || (row.1 - mtime).abs() > f64::EPSILON || row.2 as u64 != size {
            return None;
        }
        Some(ViewerCacheHit {
            layout: row
                .3
                .as_ref()
                .and_then(|s| serde_json::from_str::<Value>(s).ok()),
            summary_html: row.4,
            panels: serde_json::from_str(&row.5).unwrap_or(json!({})),
            related: serde_json::from_str(&row.6).unwrap_or(json!({})),
        })
    }

    pub fn put_viewer_cache(
        &self,
        path: &Path,
        engine: &str,
        layout: &Value,
        summary_html: &str,
        panels: &Value,
        related: &Value,
    ) {
        let path = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        let Ok((mtime, size)) = file_sig(&path) else {
            return;
        };
        let Ok(conn) = self.conn() else { return };
        let _ = conn.execute(
            r#"INSERT INTO viewer_cache(
                file_path, engine, mtime, size_bytes, layout_json, summary_html, panels_json, related_json, cached_at
            ) VALUES(?,?,?,?,?,?,?,?,?)
            ON CONFLICT(file_path) DO UPDATE SET
                engine=excluded.engine, mtime=excluded.mtime, size_bytes=excluded.size_bytes,
                layout_json=excluded.layout_json, summary_html=excluded.summary_html,
                panels_json=excluded.panels_json, related_json=excluded.related_json,
                cached_at=excluded.cached_at"#,
            params![
                path.to_string_lossy().to_string(),
                engine,
                mtime,
                size as i64,
                serde_json::to_string(layout).ok(),
                summary_html,
                serde_json::to_string(panels).unwrap_or_else(|_| "{}".into()),
                serde_json::to_string(related).unwrap_or_else(|_| "{}".into()),
                Utc::now().to_rfc3339(),
            ],
        );
    }

    pub fn delete_viewer_cache(&self, path: &Path) {
        let path = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        let Ok(conn) = self.conn() else { return };
        let _ = conn.execute(
            "DELETE FROM viewer_cache WHERE file_path=?1",
            params![path.to_string_lossy().to_string()],
        );
    }

    pub fn cache_stats(&self) -> HashMap<String, Value> {
        let mut stats = HashMap::new();
        let conn = match self.conn() {
            Ok(c) => c,
            Err(_) => return stats,
        };
        let count = |sql: &str| -> i64 { conn.query_row(sql, [], |row| row.get(0)).unwrap_or(0) };
        stats.insert(
            "indexed_files".into(),
            json!(count("SELECT COUNT(*) FROM indexed_files")),
        );
        stats.insert(
            "file_analysis".into(),
            json!(count("SELECT COUNT(*) FROM file_analysis")),
        );
        stats.insert(
            "estate_entities".into(),
            json!(count("SELECT COUNT(*) FROM estate_entities")),
        );
        stats.insert(
            "estate_edges".into(),
            json!(count("SELECT COUNT(*) FROM estate_edges")),
        );
        stats.insert(
            "vector_chunks".into(),
            json!(count("SELECT COUNT(*) FROM vector_chunks")),
        );
        stats.insert(
            "viewer_cache".into(),
            json!(count("SELECT COUNT(*) FROM viewer_cache")),
        );
        stats.insert("jcl_estate_cache".into(), json!(conn
            .query_row("SELECT COUNT(*) FROM jcl_estate_cache WHERE summaries_json IS NOT NULL AND summaries_json != '[]'", [], |row| row.get::<_, i64>(0))
            .unwrap_or(0)));
        stats.insert("db_path".into(), json!(self.path.to_string_lossy()));
        let size_mb = std::fs::metadata(&self.path)
            .map(|m| m.len() as f64 / (1024.0 * 1024.0))
            .unwrap_or(0.0);
        stats.insert("db_size_mb".into(), json!(size_mb));
        stats
    }

    pub fn save_jcl_batch(&self, summaries: &Value, errors: &[String], index_fp: &str) {
        let Ok(conn) = self.conn() else { return };
        let _ = conn.execute(
            r#"INSERT INTO jcl_estate_cache(id, summaries_json, errors_json, built_at, index_fingerprint)
               VALUES(1, ?, ?, ?, ?)
               ON CONFLICT(id) DO UPDATE SET
                   summaries_json=excluded.summaries_json,
                   errors_json=excluded.errors_json,
                   built_at=excluded.built_at,
                   index_fingerprint=excluded.index_fingerprint"#,
            params![
                serde_json::to_string(summaries).unwrap_or_else(|_| "[]".into()),
                serde_json::to_string(errors).unwrap_or_else(|_| "[]".into()),
                Utc::now().to_rfc3339(),
                index_fp,
            ],
        );
    }

    pub fn load_jcl_batch(&self, index_fp: &str) -> Option<(Value, Vec<String>)> {
        let conn = self.conn().ok()?;
        let row: (String, String, String) = conn
            .query_row(
                "SELECT summaries_json, errors_json, index_fingerprint FROM jcl_estate_cache WHERE id=1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .ok()?;
        if row.2 != index_fp {
            return None;
        }
        let summaries: Value = serde_json::from_str(&row.0).unwrap_or(json!([]));
        let errors: Vec<String> = serde_json::from_str(&row.1).unwrap_or_default();
        Some((summaries, errors))
    }

    fn map_investigation_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<InvestigationRecord> {
        let messages_json: String = row.get(4)?;
        let sources_json: String = row.get(5)?;
        let answer_blocks_json: String = row.get(6)?;
        let unverifiable_claims_json: String = row.get(7)?;
        let agent_artifacts_json: String = row.get(9)?;
        Ok(InvestigationRecord {
            id: row.get(0)?,
            title: row.get(1)?,
            query: row.get(2)?,
            narrative: row.get(3)?,
            messages: serde_json::from_str(&messages_json).unwrap_or(json!([])),
            sources: serde_json::from_str(&sources_json).unwrap_or(json!([])),
            answer_blocks: serde_json::from_str(&answer_blocks_json).unwrap_or(json!([])),
            unverifiable_claims: serde_json::from_str(&unverifiable_claims_json)
                .unwrap_or(json!([])),
            evidence_count: row.get(8)?,
            agent_artifacts: serde_json::from_str(&agent_artifacts_json).unwrap_or(json!([])),
            fingerprint: row.get(10)?,
            created_at: row.get(11)?,
            updated_at: row.get(12)?,
        })
    }

    pub fn list_investigations(&self) -> Result<Vec<InvestigationRecord>, String> {
        let conn = self.conn().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare(
                r#"SELECT id, title, query, narrative, messages_json, sources_json,
                          answer_blocks_json, unverifiable_claims_json, evidence_count,
                          agent_artifacts_json, fingerprint, created_at, updated_at
                   FROM investigations
                   ORDER BY updated_at DESC"#,
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], Self::map_investigation_row)
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| e.to_string())?);
        }
        Ok(out)
    }

    pub fn get_investigation(&self, id: &str) -> Result<Option<InvestigationRecord>, String> {
        let conn = self.conn().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare(
                r#"SELECT id, title, query, narrative, messages_json, sources_json,
                          answer_blocks_json, unverifiable_claims_json, evidence_count,
                          agent_artifacts_json, fingerprint, created_at, updated_at
                   FROM investigations WHERE id=?1"#,
            )
            .map_err(|e| e.to_string())?;
        let mut rows = stmt
            .query_map(params![id], Self::map_investigation_row)
            .map_err(|e| e.to_string())?;
        match rows.next() {
            Some(Ok(rec)) => Ok(Some(rec)),
            Some(Err(e)) => Err(e.to_string()),
            None => Ok(None),
        }
    }

    pub fn upsert_investigation(
        &self,
        record: &InvestigationRecord,
    ) -> Result<InvestigationRecord, String> {
        let conn = self.conn().map_err(|e| e.to_string())?;
        let now = Utc::now().to_rfc3339();
        let existing = self.get_investigation(&record.id)?;
        let created_at = existing
            .as_ref()
            .map(|e| e.created_at.clone())
            .unwrap_or_else(|| {
                if record.created_at.is_empty() {
                    now.clone()
                } else {
                    record.created_at.clone()
                }
            });
        let updated_at = now;
        conn.execute(
            r#"INSERT INTO investigations(
                    id, title, query, narrative, messages_json, sources_json,
                    answer_blocks_json, unverifiable_claims_json, evidence_count,
                    agent_artifacts_json, fingerprint, created_at, updated_at
               ) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)
               ON CONFLICT(id) DO UPDATE SET
                    title=excluded.title,
                    query=excluded.query,
                    narrative=excluded.narrative,
                    messages_json=excluded.messages_json,
                    sources_json=excluded.sources_json,
                    answer_blocks_json=excluded.answer_blocks_json,
                    unverifiable_claims_json=excluded.unverifiable_claims_json,
                    evidence_count=excluded.evidence_count,
                    agent_artifacts_json=excluded.agent_artifacts_json,
                    fingerprint=excluded.fingerprint,
                    updated_at=excluded.updated_at"#,
            params![
                record.id,
                record.title,
                record.query,
                record.narrative,
                serde_json::to_string(&record.messages).unwrap_or_else(|_| "[]".into()),
                serde_json::to_string(&record.sources).unwrap_or_else(|_| "[]".into()),
                serde_json::to_string(&record.answer_blocks).unwrap_or_else(|_| "[]".into()),
                serde_json::to_string(&record.unverifiable_claims).unwrap_or_else(|_| "[]".into()),
                record.evidence_count,
                serde_json::to_string(&record.agent_artifacts).unwrap_or_else(|_| "[]".into()),
                record.fingerprint,
                created_at,
                updated_at,
            ],
        )
        .map_err(|e| e.to_string())?;
        self.get_investigation(&record.id)?
            .ok_or_else(|| "Failed to read investigation after upsert".into())
    }

    pub fn delete_investigation(&self, id: &str) -> Result<bool, String> {
        let conn = self.conn().map_err(|e| e.to_string())?;
        let n = conn
            .execute("DELETE FROM investigations WHERE id=?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(n > 0)
    }

    /// Build a markdown dossier string and suggested filename for an investigation.
    pub fn export_investigation_markdown(
        &self,
        id: &str,
    ) -> Result<Option<(String, String)>, String> {
        let Some(rec) = self.get_investigation(id)? else {
            return Ok(None);
        };
        Ok(Some(investigation_to_markdown(&rec)))
    }
}

fn json_array_len(value: &Value) -> usize {
    value.as_array().map(|a| a.len()).unwrap_or(0)
}

fn investigation_to_markdown(rec: &InvestigationRecord) -> (String, String) {
    let mut md = String::new();
    md.push_str(&format!("# {}\n\n", rec.title));
    md.push_str(&format!("**Query:** {}\n\n", rec.query));
    md.push_str(&format!("**Created:** {}\n", rec.created_at));
    md.push_str(&format!("**Updated:** {}\n", rec.updated_at));
    md.push_str(&format!("**Evidence count:** {}\n", rec.evidence_count));
    if let Some(fp) = &rec.fingerprint {
        if !fp.is_empty() {
            md.push_str(&format!("**Fingerprint:** `{fp}`\n"));
        }
    }
    md.push('\n');

    if !rec.narrative.trim().is_empty() {
        md.push_str("## Narrative\n\n");
        md.push_str(rec.narrative.trim());
        md.push_str("\n\n");
    }

    md.push_str("## Analysis snapshot\n\n");
    let mut has_metadata = false;
    if let Some(sources) = rec.sources.as_array() {
        for source in sources.iter().filter(|s| s["kind"] == "analysis_metadata") {
            if let (Some(label), Some(detail)) =
                (source["label"].as_str(), source["detail"].as_str())
            {
                md.push_str(&format!("- **{label}:** {detail}\n"));
                has_metadata = true;
            }
        }
    }
    if !has_metadata {
        md.push_str("Snapshot metadata was not recorded for this investigation.\n");
    }
    md.push('\n');

    md.push_str("## Review checklist\n\n");
    md.push_str("- Confirm the analyzed source revision against the proposed change.\n");
    md.push_str("- Check unresolved dependencies and any reported analysis limits.\n");
    md.push_str(
        "- Verify claims against the cited sources and confirm regression test coverage.\n\n",
    );

    md.push_str("## Messages\n\n");
    if let Some(msgs) = rec.messages.as_array() {
        if msgs.is_empty() {
            md.push_str("_No messages._\n\n");
        } else {
            for (i, msg) in msgs.iter().enumerate() {
                let role = msg
                    .get("role")
                    .and_then(|v| v.as_str())
                    .unwrap_or("unknown");
                let content = msg.get("content").and_then(|v| v.as_str()).unwrap_or("");
                md.push_str(&format!("### {}. {}\n\n", i + 1, role));
                md.push_str(content);
                md.push_str("\n\n");
            }
        }
    } else {
        md.push_str("_No messages._\n\n");
    }

    md.push_str("## Citations / Sources\n\n");
    if let Some(sources) = rec.sources.as_array() {
        if sources.is_empty() {
            md.push_str("_None._\n\n");
        } else {
            for s in sources.iter().filter(|s| s["kind"] != "analysis_metadata") {
                let kind = s.get("kind").and_then(|v| v.as_str()).unwrap_or("source");
                let label = s.get("label").and_then(|v| v.as_str()).unwrap_or("");
                let detail = s.get("detail").and_then(|v| v.as_str()).unwrap_or("");
                if detail.is_empty() {
                    md.push_str(&format!("- **{kind}:** {label}\n"));
                } else {
                    md.push_str(&format!("- **{kind}:** {label} — {detail}\n"));
                }
            }
            md.push('\n');
        }
    } else {
        md.push_str("_None._\n\n");
    }

    md.push_str("## Unverifiable Claims\n\n");
    if let Some(claims) = rec.unverifiable_claims.as_array() {
        if claims.is_empty() {
            md.push_str("_None._\n\n");
        } else {
            for c in claims {
                let claim = c.get("claim").and_then(|v| v.as_str()).unwrap_or("");
                let reason = c.get("reason").and_then(|v| v.as_str()).unwrap_or("");
                md.push_str(&format!("- `{claim}` — {reason}\n"));
            }
            md.push('\n');
        }
    } else {
        md.push_str("_None._\n\n");
    }

    if json_array_len(&rec.answer_blocks) > 0 {
        md.push_str("## Answer Blocks\n\n");
        md.push_str("```json\n");
        md.push_str(
            &serde_json::to_string_pretty(&rec.answer_blocks).unwrap_or_else(|_| "[]".into()),
        );
        md.push_str("\n```\n\n");
    }

    if json_array_len(&rec.agent_artifacts) > 0 {
        md.push_str("## Agent Artifacts\n\n");
        md.push_str("```json\n");
        md.push_str(
            &serde_json::to_string_pretty(&rec.agent_artifacts).unwrap_or_else(|_| "[]".into()),
        );
        md.push_str("\n```\n\n");
    }

    let slug: String = rec
        .title
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else if c.is_whitespace() || c == '-' || c == '_' {
                '-'
            } else {
                '_'
            }
        })
        .collect::<String>()
        .trim_matches('-')
        .chars()
        .take(48)
        .collect();
    let slug = if slug.is_empty() {
        "investigation".to_string()
    } else {
        slug
    };
    let filename = format!("{slug}-{}.md", &rec.id[..rec.id.len().min(8)]);
    (md, filename)
}
