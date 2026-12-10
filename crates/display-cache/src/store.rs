use std::path::Path;

use chrono::Utc;
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::DisplayCacheError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotMeta {
    pub project_id: String,
    pub cache_key: String,
    pub updated_at: String,
    pub byte_size: usize,
}

pub struct DisplayCacheStore {
    conn: Connection,
}

impl DisplayCacheStore {
    pub fn open(path: &Path) -> Result<Self, DisplayCacheError> {
        let conn =
            Connection::open(path).map_err(|e| DisplayCacheError::Database(e.to_string()))?;
        conn.execute_batch(
            "PRAGMA journal_mode=WAL;
             CREATE TABLE IF NOT EXISTS display_snapshots (
               project_id TEXT NOT NULL,
               cache_key  TEXT NOT NULL,
               payload    TEXT NOT NULL,
               updated_at TEXT NOT NULL,
               PRIMARY KEY (project_id, cache_key)
             );",
        )
        .map_err(|e| DisplayCacheError::Database(e.to_string()))?;
        Ok(Self { conn })
    }

    pub fn put(
        &self,
        project_id: &str,
        cache_key: &str,
        payload: &Value,
    ) -> Result<(), DisplayCacheError> {
        let text = serde_json::to_string(payload)
            .map_err(|e| DisplayCacheError::Database(e.to_string()))?;
        let now = Utc::now().to_rfc3339();
        self.conn
            .execute(
                "INSERT INTO display_snapshots (project_id, cache_key, payload, updated_at)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(project_id, cache_key) DO UPDATE SET
                   payload = excluded.payload,
                   updated_at = excluded.updated_at",
                params![project_id, cache_key, text, now],
            )
            .map_err(|e| DisplayCacheError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn get(&self, project_id: &str, cache_key: &str) -> Result<Value, DisplayCacheError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT payload FROM display_snapshots WHERE project_id = ?1 AND cache_key = ?2",
            )
            .map_err(|e| DisplayCacheError::Database(e.to_string()))?;
        let payload: String = stmt
            .query_row(params![project_id, cache_key], |row| row.get(0))
            .map_err(|e| {
                if matches!(e, rusqlite::Error::QueryReturnedNoRows) {
                    DisplayCacheError::NotFound(format!("{project_id}:{cache_key}"))
                } else {
                    DisplayCacheError::Database(e.to_string())
                }
            })?;
        serde_json::from_str(&payload).map_err(|e| DisplayCacheError::Database(e.to_string()))
    }

    pub fn list(&self, project_id: &str) -> Result<Vec<SnapshotMeta>, DisplayCacheError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT project_id, cache_key, updated_at, length(payload) FROM display_snapshots
                 WHERE project_id = ?1 ORDER BY updated_at DESC",
            )
            .map_err(|e| DisplayCacheError::Database(e.to_string()))?;
        let rows = stmt
            .query_map(params![project_id], |row| {
                Ok(SnapshotMeta {
                    project_id: row.get(0)?,
                    cache_key: row.get(1)?,
                    updated_at: row.get(2)?,
                    byte_size: row.get::<_, i64>(3)? as usize,
                })
            })
            .map_err(|e| DisplayCacheError::Database(e.to_string()))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| DisplayCacheError::Database(e.to_string()))
    }

    pub fn delete_project(&self, project_id: &str) -> Result<usize, DisplayCacheError> {
        self.conn
            .execute(
                "DELETE FROM display_snapshots WHERE project_id = ?1",
                params![project_id],
            )
            .map_err(|e| DisplayCacheError::Database(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn put_get_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let store = DisplayCacheStore::open(&dir.path().join("cache.db")).unwrap();
        store
            .put(
                "p1",
                "estate/graph",
                &json!({ "entities": [], "edges": [] }),
            )
            .unwrap();
        let got = store.get("p1", "estate/graph").unwrap();
        assert_eq!(got["entities"], json!([]));
        let list = store.list("p1").unwrap();
        assert_eq!(list.len(), 1);
    }
}
