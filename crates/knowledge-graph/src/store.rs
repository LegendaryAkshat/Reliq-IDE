use std::collections::HashMap;

use reliq_knowledge::{Document, DocumentChunk, ChunkId, DocumentId};
use reliq_entity_resolution::KnownEntity;
use crate::schema::{GraphNode, GraphEdge, NodeId, EdgeId, CanonicalEntity, EntityAlias};

/// The GraphStore trait represents the abstracted connection pool
/// to the underlying database (SQLite, PostgreSQL, etc.)
pub trait GraphStore: Send + Sync {
    /// Start a new transactional session
    fn begin_session(&self) -> anyhow::Result<Box<dyn GraphSession + '_>>;

    /// Retrieve a single node by its NodeId without a session
    fn get_node(&self, id: &NodeId) -> anyhow::Result<Option<GraphNode>>;

    /// Retrieve a single edge by its EdgeId without a session
    fn get_edge(&self, id: &EdgeId) -> anyhow::Result<Option<GraphEdge>>;

    /// Fetch all outgoing neighbors and edges connected to a node
    fn get_neighbors(&self, id: &NodeId) -> anyhow::Result<Vec<(GraphEdge, GraphNode)>>;

    /// Fetch all incoming neighbors and edges connected to a node
    fn get_inbound_neighbors(&self, id: &NodeId) -> anyhow::Result<Vec<(GraphEdge, GraphNode)>>;

    /// Fetch all nodes in the graph
    fn get_all_nodes(&self) -> anyhow::Result<Vec<GraphNode>>;

    /// Fetch all edges in the graph
    fn get_all_edges(&self) -> anyhow::Result<Vec<GraphEdge>>;

    /// Fetch all document chunks in the store
    fn get_all_chunks(&self) -> anyhow::Result<Vec<DocumentChunk>> {
        Ok(Vec::new())
    }

    /// Fetch all raw documents in the store
    fn get_all_documents(&self) -> anyhow::Result<Vec<Document>> {
        Ok(Vec::new())
    }

    /// Retrieve a single document by its DocumentId
    fn get_document(&self, _id: &DocumentId) -> anyhow::Result<Option<Document>> {
        Ok(None)
    }

    /// Retrieve a single document chunk by its ChunkId
    fn get_chunk(&self, _id: &ChunkId) -> anyhow::Result<Option<DocumentChunk>> {
        Ok(None)
    }
}

/// The GraphSession trait wraps database-modifying operations inside a transaction
pub trait GraphSession: Send {
    /// Insert or update a node
    fn insert_node(&mut self, node: &GraphNode) -> anyhow::Result<()>;

    /// Insert or update an edge
    fn insert_edge(&mut self, edge: &GraphEdge) -> anyhow::Result<()>;

    /// Delete a node and all of its incoming/outgoing edges
    fn delete_node(&mut self, id: &NodeId) -> anyhow::Result<()>;

    /// Delete a single edge
    fn delete_edge(&mut self, id: &EdgeId) -> anyhow::Result<()>;

    /// Save a raw document
    fn save_document(&mut self, doc: &Document) -> anyhow::Result<()>;

    /// Save a document chunk
    fn save_chunk(&mut self, chunk: &DocumentChunk) -> anyhow::Result<()>;

    /// Link a document chunk to a graph entity node
    fn link_chunk(&mut self, entity_id: &NodeId, chunk_id: &ChunkId) -> anyhow::Result<()>;

    /// Fetch all chunks linked to an entity
    fn get_linked_chunks(&self, entity_id: &NodeId) -> anyhow::Result<Vec<ChunkId>>;

    /// Insert a canonical entity descriptor
    fn insert_canonical_entity(&mut self, entity: &CanonicalEntity) -> anyhow::Result<()>;

    /// Register or update an entity alias mapping
    fn insert_alias(&mut self, alias: &EntityAlias) -> anyhow::Result<()>;

    /// Fetch all registered canonical entities and their aliases for resolution mapping
    fn get_known_entities(&self) -> anyhow::Result<Vec<KnownEntity>>;

    /// Fetch all explicit human override mappings (alias string -> canonical ID string)
    fn get_human_overrides(&self) -> anyhow::Result<HashMap<String, String>>;

    /// Commit the transaction
    fn commit(self: Box<Self>) -> anyhow::Result<()>;

    /// Rollback the transaction
    fn rollback(self: Box<Self>) -> anyhow::Result<()>;
}
