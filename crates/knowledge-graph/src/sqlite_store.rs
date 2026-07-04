use rusqlite::{Connection, params};
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

use crate::schema::{CanonicalEntity, EdgeId, EntityAlias, GraphEdge, GraphNode, NodeId};
use crate::store::{GraphSession, GraphStore};
use reliq_entity_resolution::KnownEntity;
use reliq_knowledge::{ChunkId, Document, DocumentChunk, DocumentId, EntityId};

pub struct MigrationRunner;

impl MigrationRunner {
    pub fn run_migrations(conn: &mut Connection) -> anyhow::Result<()> {
        let sql_001 = include_str!("../migrations/001_initial.sql");
        let sql_002 = include_str!("../migrations/002_aliases.sql");
        let sql_003 = include_str!("../migrations/003_documents.sql");

        conn.execute_batch(sql_001)?;
        conn.execute_batch(sql_002)?;
        conn.execute_batch(sql_003)?;
        Ok(())
    }
}

pub struct SqliteGraphStore {
    conn: Arc<Mutex<Connection>>,
}

impl SqliteGraphStore {
    pub fn open(path: &Path) -> anyhow::Result<Self> {
        let mut conn = Connection::open(path)?;
        MigrationRunner::run_migrations(&mut conn)?;
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    pub fn open_in_memory() -> anyhow::Result<Self> {
        let mut conn = Connection::open_in_memory()?;
        MigrationRunner::run_migrations(&mut conn)?;
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }
}

impl GraphStore for SqliteGraphStore {
    fn begin_session(&self) -> anyhow::Result<Box<dyn GraphSession + '_>> {
        let conn = self.conn.lock().unwrap();
        // Since transaction needs lifetime, let's use raw sql transactions
        // We'll execute BEGIN/COMMIT/ROLLBACK manually inside a session structure
        // to simplify thread-safe lifetime issues of Mutex guards.
        conn.execute("BEGIN TRANSACTION", [])?;
        Ok(Box::new(SqliteGraphSession {
            store: self,
            active: true,
        }))
    }

    fn get_node(&self, id: &NodeId) -> anyhow::Result<Option<GraphNode>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT labels, properties, provenance, version FROM graph_nodes WHERE id = ?1",
        )?;
        let mut rows = stmt.query(params![id.0])?;

        if let Some(row) = rows.next()? {
            let labels_json: String = row.get(0)?;
            let properties_json: String = row.get(1)?;
            let provenance_json: String = row.get(2)?;
            let version: u32 = row.get(3)?;

            Ok(Some(GraphNode {
                id: id.clone(),
                labels: serde_json::from_str(&labels_json)?,
                properties: serde_json::from_str(&properties_json)?,
                provenance: serde_json::from_str(&provenance_json)?,
                version,
            }))
        } else {
            Ok(None)
        }
    }

    fn get_edge(&self, id: &EdgeId) -> anyhow::Result<Option<GraphEdge>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT source, target, edge_type, properties, confidence, provenance FROM graph_edges WHERE id = ?1")?;
        let mut rows = stmt.query(params![id.0])?;

        if let Some(row) = rows.next()? {
            let source: String = row.get(0)?;
            let target: String = row.get(1)?;
            let edge_type: String = row.get(2)?;
            let properties_json: String = row.get(3)?;
            let confidence_json: String = row.get(4)?;
            let provenance_json: String = row.get(5)?;

            Ok(Some(GraphEdge {
                id: id.clone(),
                source: NodeId::new(source),
                target: NodeId::new(target),
                edge_type,
                properties: serde_json::from_str(&properties_json)?,
                confidence: serde_json::from_str(&confidence_json)?,
                provenance: serde_json::from_str(&provenance_json)?,
            }))
        } else {
            Ok(None)
        }
    }

    fn get_neighbors(&self, id: &NodeId) -> anyhow::Result<Vec<(GraphEdge, GraphNode)>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT e.id, e.target, e.edge_type, e.properties, e.confidence, e.provenance, \
                    n.labels, n.properties, n.provenance, n.version \
             FROM graph_edges e \
             JOIN graph_nodes n ON e.target = n.id \
             WHERE e.source = ?1",
        )?;
        let mut rows = stmt.query(params![id.0])?;
        let mut results = Vec::new();

        while let Some(row) = rows.next()? {
            let edge_id: String = row.get(0)?;
            let target_id: String = row.get(1)?;
            let edge_type: String = row.get(2)?;
            let edge_props_json: String = row.get(3)?;
            let edge_conf_json: String = row.get(4)?;
            let edge_prov_json: String = row.get(5)?;

            let node_labels_json: String = row.get(6)?;
            let node_props_json: String = row.get(7)?;
            let node_prov_json: String = row.get(8)?;
            let node_version: u32 = row.get(9)?;

            let node = GraphNode {
                id: NodeId::new(&target_id),
                labels: serde_json::from_str(&node_labels_json)?,
                properties: serde_json::from_str(&node_props_json)?,
                provenance: serde_json::from_str(&node_prov_json)?,
                version: node_version,
            };

            let edge = GraphEdge {
                id: EdgeId::new(edge_id),
                source: id.clone(),
                target: NodeId::new(target_id),
                edge_type,
                properties: serde_json::from_str(&edge_props_json)?,
                confidence: serde_json::from_str(&edge_conf_json)?,
                provenance: serde_json::from_str(&edge_prov_json)?,
            };

            results.push((edge, node));
        }

        Ok(results)
    }

    fn get_inbound_neighbors(&self, id: &NodeId) -> anyhow::Result<Vec<(GraphEdge, GraphNode)>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT e.id, e.source, e.edge_type, e.properties, e.confidence, e.provenance, \
                    n.labels, n.properties, n.provenance, n.version \
             FROM graph_edges e \
             JOIN graph_nodes n ON e.source = n.id \
             WHERE e.target = ?1",
        )?;
        let mut rows = stmt.query(params![id.0])?;
        let mut results = Vec::new();

        while let Some(row) = rows.next()? {
            let edge_id: String = row.get(0)?;
            let source_id: String = row.get(1)?;
            let edge_type: String = row.get(2)?;
            let edge_props_json: String = row.get(3)?;
            let edge_conf_json: String = row.get(4)?;
            let edge_prov_json: String = row.get(5)?;

            let node_labels_json: String = row.get(6)?;
            let node_props_json: String = row.get(7)?;
            let node_prov_json: String = row.get(8)?;
            let node_version: u32 = row.get(9)?;

            let node = GraphNode {
                id: NodeId::new(&source_id),
                labels: serde_json::from_str(&node_labels_json)?,
                properties: serde_json::from_str(&node_props_json)?,
                provenance: serde_json::from_str(&node_prov_json)?,
                version: node_version,
            };

            let edge = GraphEdge {
                id: EdgeId::new(edge_id),
                source: NodeId::new(source_id),
                target: id.clone(),
                edge_type,
                properties: serde_json::from_str(&edge_props_json)?,
                confidence: serde_json::from_str(&edge_conf_json)?,
                provenance: serde_json::from_str(&edge_prov_json)?,
            };

            results.push((edge, node));
        }

        Ok(results)
    }

    fn get_all_nodes(&self) -> anyhow::Result<Vec<GraphNode>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt =
            conn.prepare("SELECT id, labels, properties, provenance, version FROM graph_nodes")?;
        let mut rows = stmt.query([])?;
        let mut nodes = Vec::new();

        while let Some(row) = rows.next()? {
            let id: String = row.get(0)?;
            let labels_json: String = row.get(1)?;
            let properties_json: String = row.get(2)?;
            let provenance_json: String = row.get(3)?;
            let version: u32 = row.get(4)?;

            nodes.push(GraphNode {
                id: NodeId::new(id),
                labels: serde_json::from_str(&labels_json)?,
                properties: serde_json::from_str(&properties_json)?,
                provenance: serde_json::from_str(&provenance_json)?,
                version,
            });
        }
        Ok(nodes)
    }

    fn get_all_edges(&self) -> anyhow::Result<Vec<GraphEdge>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT id, source, target, edge_type, properties, confidence, provenance FROM graph_edges")?;
        let mut rows = stmt.query([])?;
        let mut edges = Vec::new();

        while let Some(row) = rows.next()? {
            let id: String = row.get(0)?;
            let source: String = row.get(1)?;
            let target: String = row.get(2)?;
            let edge_type: String = row.get(3)?;
            let properties_json: String = row.get(4)?;
            let confidence_json: String = row.get(5)?;
            let provenance_json: String = row.get(6)?;

            edges.push(GraphEdge {
                id: EdgeId::new(id),
                source: NodeId::new(source),
                target: NodeId::new(target),
                edge_type,
                properties: serde_json::from_str(&properties_json)?,
                confidence: serde_json::from_str(&confidence_json)?,
                provenance: serde_json::from_str(&provenance_json)?,
            });
        }
        Ok(edges)
    }

    fn get_all_chunks(&self) -> anyhow::Result<Vec<DocumentChunk>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT id, document_id, chunk_index, raw_body, normalized_body, summary, language, mime_type, encoding, embedding_ref, provenance, metadata_json FROM document_chunks")?;
        let mut rows = stmt.query([])?;
        let mut chunks = Vec::new();

        while let Some(row) = rows.next()? {
            let id: String = row.get(0)?;
            let doc_id: String = row.get(1)?;
            let chunk_index_val: u32 = row.get(2)?;
            let raw_body: String = row.get(3)?;
            let normalized_body: String = row.get(4)?;
            let summary: Option<String> = row.get(5)?;
            let language: Option<String> = row.get(6)?;
            let mime_type: String = row.get(7)?;
            let encoding: String = row.get(8)?;
            let embedding_ref_str: Option<String> = row.get(9)?;
            let provenance_json: String = row.get(10)?;
            let metadata_json: String = row.get(11)?;

            let embedding_ref = if let Some(ref s) = embedding_ref_str {
                if let Ok(u) = uuid::Uuid::parse_str(s) {
                    Some(reliq_knowledge::EmbeddingId(u))
                } else {
                    None
                }
            } else {
                None
            };

            chunks.push(DocumentChunk {
                id: reliq_knowledge::ChunkId(uuid::Uuid::parse_str(&id)?),
                document_id: reliq_knowledge::DocumentId(uuid::Uuid::parse_str(&doc_id)?),
                chunk_index: chunk_index_val,
                raw_body,
                normalized_body,
                summary,
                language: language.unwrap_or_default(),
                mime_type,
                encoding,
                embedding_ref,
                provenance: serde_json::from_str(&provenance_json)?,
                metadata: serde_json::from_str(&metadata_json)?,
                linked_entities: Vec::new(),
            });
        }
        Ok(chunks)
    }

    fn get_all_documents(&self) -> anyhow::Result<Vec<Document>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT id, source_type, title, raw_content, normalized_content, mime_type, encoding, language, provenance, metadata_json FROM documents")?;
        let mut rows = stmt.query([])?;
        let mut docs = Vec::new();

        while let Some(row) = rows.next()? {
            let id: String = row.get(0)?;
            let source_type_str: String = row.get(1)?;
            let title: String = row.get(2)?;
            let raw_content: String = row.get(3)?;
            let normalized_content: String = row.get(4)?;
            let mime_type: String = row.get(5)?;
            let encoding: String = row.get(6)?;
            let language: String = row.get(7)?;
            let provenance_json: String = row.get(8)?;
            let metadata_json: String = row.get(9)?;

            use std::str::FromStr;
            docs.push(Document {
                id: reliq_knowledge::DocumentId(uuid::Uuid::parse_str(&id)?),
                source_type: reliq_knowledge::SourceType::from_str(&source_type_str)
                    .unwrap_or(reliq_knowledge::SourceType::Text),
                title,
                raw_content,
                normalized_content,
                mime_type,
                encoding,
                language,
                provenance: serde_json::from_str(&provenance_json)?,
                metadata: serde_json::from_str(&metadata_json)?,
            });
        }
        Ok(docs)
    }

    fn get_document(&self, id: &DocumentId) -> anyhow::Result<Option<Document>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT source_type, title, raw_content, normalized_content, mime_type, encoding, language, provenance, metadata_json FROM documents WHERE id = ?1")?;
        let mut rows = stmt.query(params![id.to_string()])?;

        if let Some(row) = rows.next()? {
            let source_type_str: String = row.get(0)?;
            let title: String = row.get(1)?;
            let raw_content: String = row.get(2)?;
            let normalized_content: String = row.get(3)?;
            let mime_type: String = row.get(4)?;
            let encoding: String = row.get(5)?;
            let language: String = row.get(6)?;
            let provenance_json: String = row.get(7)?;
            let metadata_json: String = row.get(8)?;

            use std::str::FromStr;
            Ok(Some(Document {
                id: *id,
                source_type: reliq_knowledge::SourceType::from_str(&source_type_str)
                    .unwrap_or(reliq_knowledge::SourceType::Text),
                title,
                raw_content,
                normalized_content,
                mime_type,
                encoding,
                language,
                provenance: serde_json::from_str(&provenance_json)?,
                metadata: serde_json::from_str(&metadata_json)?,
            }))
        } else {
            Ok(None)
        }
    }

    fn get_chunk(&self, id: &ChunkId) -> anyhow::Result<Option<DocumentChunk>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT document_id, chunk_index, raw_body, normalized_body, summary, language, mime_type, encoding, embedding_ref, provenance, metadata_json FROM document_chunks WHERE id = ?1")?;
        let mut rows = stmt.query(params![id.to_string()])?;

        if let Some(row) = rows.next()? {
            let doc_id: String = row.get(0)?;
            let chunk_index_val: u32 = row.get(1)?;
            let raw_body: String = row.get(2)?;
            let normalized_body: String = row.get(3)?;
            let summary: Option<String> = row.get(4)?;
            let language: Option<String> = row.get(5)?;
            let mime_type: String = row.get(6)?;
            let encoding: String = row.get(7)?;
            let embedding_ref_str: Option<String> = row.get(8)?;
            let provenance_json: String = row.get(9)?;
            let metadata_json: String = row.get(10)?;

            let embedding_ref = if let Some(ref s) = embedding_ref_str {
                if let Ok(u) = uuid::Uuid::parse_str(s) {
                    Some(reliq_knowledge::EmbeddingId(u))
                } else {
                    None
                }
            } else {
                None
            };

            Ok(Some(DocumentChunk {
                id: *id,
                document_id: reliq_knowledge::DocumentId(uuid::Uuid::parse_str(&doc_id)?),
                chunk_index: chunk_index_val,
                raw_body,
                normalized_body,
                summary,
                language: language.unwrap_or_default(),
                mime_type,
                encoding,
                embedding_ref,
                provenance: serde_json::from_str(&provenance_json)?,
                metadata: serde_json::from_str(&metadata_json)?,
                linked_entities: Vec::new(),
            }))
        } else {
            Ok(None)
        }
    }
}

pub struct SqliteGraphSession<'a> {
    store: &'a SqliteGraphStore,
    active: bool,
}

impl<'a> Drop for SqliteGraphSession<'a> {
    fn drop(&mut self) {
        if self.active {
            let conn = self.store.conn.lock().unwrap();
            let _ = conn.execute("ROLLBACK TRANSACTION", []);
        }
    }
}

impl<'a> GraphSession for SqliteGraphSession<'a> {
    fn insert_node(&mut self, node: &GraphNode) -> anyhow::Result<()> {
        let conn = self.store.conn.lock().unwrap();
        let labels_json = serde_json::to_string(&node.labels)?;
        let properties_json = serde_json::to_string(&node.properties)?;
        let provenance_json = serde_json::to_string(&node.provenance)?;

        conn.execute(
            "INSERT OR REPLACE INTO graph_nodes (id, labels, properties, provenance, version) \
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                node.id.0,
                labels_json,
                properties_json,
                provenance_json,
                node.version
            ],
        )?;
        Ok(())
    }

    fn insert_edge(&mut self, edge: &GraphEdge) -> anyhow::Result<()> {
        let conn = self.store.conn.lock().unwrap();
        let properties_json = serde_json::to_string(&edge.properties)?;
        let confidence_json = serde_json::to_string(&edge.confidence)?;
        let provenance_json = serde_json::to_string(&edge.provenance)?;

        conn.execute(
            "INSERT OR REPLACE INTO graph_edges (id, source, target, edge_type, properties, confidence, provenance) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![edge.id.0, edge.source.0, edge.target.0, edge.edge_type, properties_json, confidence_json, provenance_json],
        )?;
        Ok(())
    }

    fn delete_node(&mut self, id: &NodeId) -> anyhow::Result<()> {
        let conn = self.store.conn.lock().unwrap();
        conn.execute("DELETE FROM graph_nodes WHERE id = ?1", params![id.0])?;
        Ok(())
    }

    fn delete_edge(&mut self, id: &EdgeId) -> anyhow::Result<()> {
        let conn = self.store.conn.lock().unwrap();
        conn.execute("DELETE FROM graph_edges WHERE id = ?1", params![id.0])?;
        Ok(())
    }

    fn save_document(&mut self, doc: &Document) -> anyhow::Result<()> {
        let conn = self.store.conn.lock().unwrap();
        let provenance_json = serde_json::to_string(&doc.provenance)?;
        let metadata_json = serde_json::to_string(&doc.metadata)?;

        conn.execute(
            "INSERT OR REPLACE INTO documents (id, source_type, title, raw_content, normalized_content, mime_type, encoding, language, provenance, metadata_json) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![doc.id.to_string(), doc.source_type.as_str(), doc.title, doc.raw_content, doc.normalized_content, doc.mime_type, doc.encoding, doc.language, provenance_json, metadata_json],
        )?;
        Ok(())
    }

    fn save_chunk(&mut self, chunk: &DocumentChunk) -> anyhow::Result<()> {
        let conn = self.store.conn.lock().unwrap();
        let provenance_json = serde_json::to_string(&chunk.provenance)?;
        let metadata_json = serde_json::to_string(&chunk.metadata)?;
        let embedding_str = chunk.embedding_ref.map(|e| e.to_string());

        conn.execute(
            "INSERT OR REPLACE INTO document_chunks (id, document_id, chunk_index, raw_body, normalized_body, summary, language, mime_type, encoding, embedding_ref, provenance, metadata_json) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![chunk.id.to_string(), chunk.document_id.to_string(), chunk.chunk_index, chunk.raw_body, chunk.normalized_body, chunk.summary, chunk.language, chunk.mime_type, chunk.encoding, embedding_str, provenance_json, metadata_json],
        )?;
        Ok(())
    }

    fn link_chunk(&mut self, entity_id: &NodeId, chunk_id: &ChunkId) -> anyhow::Result<()> {
        let conn = self.store.conn.lock().unwrap();
        conn.execute(
            "INSERT OR IGNORE INTO entity_chunk_links (entity_id, chunk_id) VALUES (?1, ?2)",
            params![entity_id.0, chunk_id.to_string()],
        )?;
        Ok(())
    }

    fn get_linked_chunks(&self, entity_id: &NodeId) -> anyhow::Result<Vec<ChunkId>> {
        let conn = self.store.conn.lock().unwrap();
        let mut stmt =
            conn.prepare("SELECT chunk_id FROM entity_chunk_links WHERE entity_id = ?1")?;
        let mut rows = stmt.query(params![entity_id.0])?;
        let mut list = Vec::new();

        while let Some(row) = rows.next()? {
            let chunk_id_str: String = row.get(0)?;
            if let Ok(cid) = uuid::Uuid::parse_str(&chunk_id_str) {
                list.push(ChunkId(cid));
            }
        }
        Ok(list)
    }

    fn insert_canonical_entity(&mut self, entity: &CanonicalEntity) -> anyhow::Result<()> {
        let conn = self.store.conn.lock().unwrap();
        let properties_json = serde_json::to_string(&entity.properties)?;
        let provenance_json = serde_json::to_string(&entity.provenance)?;

        conn.execute(
            "INSERT OR REPLACE INTO canonical_entities (id, canonical_name, description, properties, provenance) \
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![entity.id.0, entity.canonical_name, entity.description, properties_json, provenance_json],
        )?;
        Ok(())
    }

    fn insert_alias(&mut self, alias: &EntityAlias) -> anyhow::Result<()> {
        let conn = self.store.conn.lock().unwrap();
        let confidence_json = serde_json::to_string(&alias.confidence)?;
        let is_override = if alias.is_human_override { 1 } else { 0 };

        conn.execute(
            "INSERT OR REPLACE INTO entity_aliases (alias, canonical_id, confidence, is_human_override) \
             VALUES (?1, ?2, ?3, ?4)",
            params![alias.alias, alias.canonical_id.0, confidence_json, is_override],
        )?;
        Ok(())
    }

    fn get_known_entities(&self) -> anyhow::Result<Vec<KnownEntity>> {
        let conn = self.store.conn.lock().unwrap();

        // Query canonical entities
        let mut stmt_entities =
            conn.prepare("SELECT id, canonical_name FROM canonical_entities")?;
        let mut rows_entities = stmt_entities.query([])?;

        let mut known_map = HashMap::new();
        while let Some(row) = rows_entities.next()? {
            let id: String = row.get(0)?;
            let name: String = row.get(1)?;
            known_map.insert(id.clone(), (name, Vec::new()));
        }

        // Query aliases to fill
        let mut stmt_aliases = conn.prepare("SELECT alias, canonical_id FROM entity_aliases")?;
        let mut rows_aliases = stmt_aliases.query([])?;
        while let Some(row) = rows_aliases.next()? {
            let alias: String = row.get(0)?;
            let canonical_id: String = row.get(1)?;
            if let Some(entry) = known_map.get_mut(&canonical_id) {
                entry.1.push(alias);
            }
        }

        let mut list = Vec::new();
        for (id, (name, aliases)) in known_map {
            list.push(KnownEntity {
                id: EntityId::new(id),
                canonical_name: name,
                aliases,
            });
        }

        Ok(list)
    }

    fn get_human_overrides(&self) -> anyhow::Result<HashMap<String, String>> {
        let conn = self.store.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT alias, canonical_id FROM entity_aliases WHERE is_human_override = 1",
        )?;
        let mut rows = stmt.query([])?;
        let mut map = HashMap::new();

        while let Some(row) = rows.next()? {
            let alias: String = row.get(0)?;
            let canonical_id: String = row.get(1)?;
            map.insert(alias, canonical_id);
        }
        Ok(map)
    }

    fn commit(mut self: Box<Self>) -> anyhow::Result<()> {
        let conn = self.store.conn.lock().unwrap();
        conn.execute("COMMIT TRANSACTION", [])?;
        self.active = false;
        Ok(())
    }

    fn rollback(mut self: Box<Self>) -> anyhow::Result<()> {
        let conn = self.store.conn.lock().unwrap();
        conn.execute("ROLLBACK TRANSACTION", [])?;
        self.active = false;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use reliq_knowledge::Provenance;

    #[test]
    fn test_sqlite_graph_store_basic() {
        let store = SqliteGraphStore::open_in_memory().unwrap();
        let prov = Provenance::new_system("test", "test", "test", "123", "manual");
        let node_id = NodeId::new("prog:ATMWITDL");

        let mut session = store.begin_session().unwrap();
        let node = GraphNode::new(
            node_id.clone(),
            vec!["Program".to_string()],
            HashMap::new(),
            prov,
        );
        session.insert_node(&node).unwrap();
        session.commit().unwrap();

        let fetched = store.get_node(&node_id).unwrap().unwrap();
        assert_eq!(fetched.id, node_id);
        assert_eq!(fetched.labels[0], "Program");
    }
}
