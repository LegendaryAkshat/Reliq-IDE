use serde_json::json;
use std::collections::HashMap;

use reliq_entity_resolution::{KnownEntity, resolve};
use reliq_graph_algorithms::detect_cycles;
use reliq_knowledge::{
    ChunkId, Confidence, Document, DocumentChunk, DocumentId, Provenance, SourceType,
};
use reliq_knowledge_graph::schema::{CanonicalEntity, EntityAlias, GraphEdge, GraphNode, NodeId};
use reliq_knowledge_graph::sqlite_store::SqliteGraphStore;
use reliq_knowledge_graph::store::GraphStore;
use reliq_knowledge_graph::traversal::{
    BfsTraversalStrategy, TraversalDirection, TraversalEngine, TraversalRequest,
};

fn main() -> anyhow::Result<()> {
    println!("================================================================================");
    println!("RELIQ - Phase 2 Vertical Slice Integration");
    println!("================================================================================");

    // 1. Ingesting a markdown Requirement document chunk
    println!("\n[Step 1] Ingesting markdown Requirement document chunk...");
    let prov = Provenance::new_system(
        "vertical_slice",
        "local_fs",
        "docs/requirements/dep_processing.md",
        "checksum_abc123",
        "ast_deterministic",
    );
    let doc_id = DocumentId::new();

    let raw_text = r#"
# Requirement REQ-4452: Deposit Processing Batch Step
This batch step runs JCL job `CBL-DEP-ACCT-PGM` which initiates the deposit account transaction handler.
It reads from copybook `DEPOSIT-RECORD` and updates the DB2 database table `DEPOSIT_DB_TABLE`.
It then updates the transaction ledger, calling `LEDGER-UPD-PGM`.
"#;

    let doc = Document {
        id: doc_id,
        source_type: SourceType::ConfluencePage,
        title: "Deposit Processing Requirement".to_string(),
        raw_content: raw_text.to_string(),
        normalized_content: raw_text.to_string(),
        mime_type: "text/markdown".to_string(),
        encoding: "utf-8".to_string(),
        language: "en".to_string(),
        provenance: prov.clone(),
        metadata: serde_json::Value::Null,
    };

    let chunk = DocumentChunk {
        id: ChunkId::new(),
        document_id: doc_id,
        chunk_index: 0,
        raw_body: raw_text.to_string(),
        normalized_body: raw_text.to_string(),
        summary: Some(
            "Deposit account JCL job updates DB2 deposit table and calls ledger update program."
                .to_string(),
        ),
        language: "en".to_string(),
        mime_type: "text/markdown".to_string(),
        encoding: "utf-8".to_string(),
        embedding_ref: None,
        linked_entities: vec![],
        provenance: prov.clone(),
        metadata: serde_json::Value::Null,
    };

    println!("   Ingested Document: '{}' (ID: {})", doc.title, doc.id);
    println!("   Ingested Chunk ID: {}", chunk.id);

    // 2. Clean, normalize and canonicalise requirements text to identify program references
    println!("\n[Step 2] Cleaning, normalizing, and canonicalizing identifiers from chunk...");

    // We extracted some candidate identifier names from the text:
    let candidates = vec![
        "CBL-DEP-ACCT-PGM",
        "DEPOSIT-RECORD",
        "DEPOSIT_DB_TABLE",
        "LEDGER-UPD-PGM",
    ];

    // Establish known canonical entities in our system
    let known_entities = vec![
        KnownEntity {
            id: reliq_knowledge::EntityId::new("deposit_account"),
            canonical_name: "Deposit Account Handler".to_string(),
            aliases: vec!["CBL_DEP_ACCT_PGM".to_string()],
        },
        KnownEntity {
            id: reliq_knowledge::EntityId::new("deposit_record"),
            canonical_name: "Deposit Record Layout".to_string(),
            aliases: vec!["DEPOSIT_RECORD".to_string()],
        },
        KnownEntity {
            id: reliq_knowledge::EntityId::new("deposit_table"),
            canonical_name: "Deposit DB Table".to_string(),
            aliases: vec!["DEPOSIT_DB_TABLE".to_string()],
        },
        KnownEntity {
            id: reliq_knowledge::EntityId::new("ledger_update"),
            canonical_name: "Ledger Update Program".to_string(),
            aliases: vec!["LEDGER_UPD_PGM".to_string()],
        },
    ];

    let overrides = HashMap::new();

    let mut resolved_mapping = HashMap::new();
    for candidate in &candidates {
        println!("   Resolving candidate: '{}'", candidate);
        match resolve(candidate, &known_entities, &overrides) {
            Ok((entity_id, confidence)) => {
                println!(
                    "     => Resolved to ID: '{}' (Confidence: {:.2}, Method: {})",
                    entity_id.0, confidence.value, confidence.method
                );
                resolved_mapping.insert(candidate.to_string(), (entity_id, confidence));
            }
            Err(e) => {
                println!("     => Resolution failed: {:?}", e);
            }
        }
    }

    // 3. Build JCL, COBOL, Copybook, and DB2 nodes/edges
    println!("\n[Step 3] Building graph node and edge objects...");

    // Create nodes
    let node_deposit_pgm = GraphNode::new(
        NodeId::new("deposit_account"),
        vec!["CobolProgram".to_string(), "CanonicalEntity".to_string()],
        {
            let mut props = HashMap::new();
            props.insert("name".to_string(), json!("Deposit Account Handler"));
            props
        },
        prov.clone(),
    );

    let node_deposit_rec = GraphNode::new(
        NodeId::new("deposit_record"),
        vec!["Copybook".to_string(), "CanonicalEntity".to_string()],
        {
            let mut props = HashMap::new();
            props.insert("name".to_string(), json!("Deposit Record Layout"));
            props
        },
        prov.clone(),
    );

    let node_deposit_tbl = GraphNode::new(
        NodeId::new("deposit_table"),
        vec!["Db2Table".to_string(), "CanonicalEntity".to_string()],
        {
            let mut props = HashMap::new();
            props.insert("name".to_string(), json!("Deposit DB Table"));
            props
        },
        prov.clone(),
    );

    let node_ledger_pgm = GraphNode::new(
        NodeId::new("ledger_update"),
        vec!["CobolProgram".to_string(), "CanonicalEntity".to_string()],
        {
            let mut props = HashMap::new();
            props.insert("name".to_string(), json!("Ledger Update Program"));
            props
        },
        prov.clone(),
    );

    // Create edges
    let edge_pgm_to_rec = GraphEdge::new(
        NodeId::new("deposit_account"),
        NodeId::new("deposit_record"),
        "INCLUDES".to_string(),
        HashMap::new(),
        Confidence::deterministic(),
        prov.clone(),
    );

    let edge_pgm_to_tbl = GraphEdge::new(
        NodeId::new("deposit_account"),
        NodeId::new("deposit_table"),
        "UPDATES".to_string(),
        HashMap::new(),
        Confidence::deterministic(),
        prov.clone(),
    );

    let edge_pgm_to_ledger = GraphEdge::new(
        NodeId::new("deposit_account"),
        NodeId::new("ledger_update"),
        "CALLS".to_string(),
        HashMap::new(),
        Confidence::deterministic(),
        prov.clone(),
    );

    // Let's add a back-edge to create a cycle for demonstration!
    // ledger_update -> deposit_account
    let edge_cycle = GraphEdge::new(
        NodeId::new("ledger_update"),
        NodeId::new("deposit_account"),
        "CALLS".to_string(),
        HashMap::new(),
        Confidence::deterministic(),
        prov.clone(),
    );

    // 4. Open in-memory graph store and execute inserts
    println!("\n[Step 4] Opening SqliteGraphStore (in-memory) and executing inserts...");
    let store = SqliteGraphStore::open_in_memory()?;
    let mut session = store.begin_session()?;

    // Save document and chunk
    session.save_document(&doc)?;
    session.save_chunk(&chunk)?;

    // Insert canonical entity descriptors
    for known in &known_entities {
        session.insert_canonical_entity(&CanonicalEntity {
            id: NodeId::new(&known.id.0),
            canonical_name: known.canonical_name.clone(),
            description: None,
            properties: HashMap::new(),
            provenance: prov.clone(),
        })?;
        for alias in &known.aliases {
            session.insert_alias(&EntityAlias {
                alias: alias.clone(),
                canonical_id: NodeId::new(&known.id.0),
                confidence: Confidence::deterministic(),
                is_human_override: false,
            })?;
        }
    }

    // Insert nodes
    session.insert_node(&node_deposit_pgm)?;
    session.insert_node(&node_deposit_rec)?;
    session.insert_node(&node_deposit_tbl)?;
    session.insert_node(&node_ledger_pgm)?;

    // Insert edges
    session.insert_edge(&edge_pgm_to_rec)?;
    session.insert_edge(&edge_pgm_to_tbl)?;
    session.insert_edge(&edge_pgm_to_ledger)?;
    session.insert_edge(&edge_cycle)?;

    // Link chunks
    session.link_chunk(&NodeId::new("deposit_account"), &chunk.id)?;
    session.link_chunk(&NodeId::new("ledger_update"), &chunk.id)?;

    session.commit()?;
    println!("   Successfully inserted 4 nodes, 4 edges, 1 doc, 1 chunk, and linked them!");

    // 5. Run neighborhood traversals and cycle checks
    println!("\n[Step 5] Running neighborhood traversals and cycle checks...");

    let traversal_req = TraversalRequest {
        start_node: NodeId::new("deposit_account"),
        max_depth: 3,
        direction: TraversalDirection::Outbound,
        allowed_edge_types: None,
        allowed_node_labels: None,
    };

    println!("   Running BFS Outbound Traversal from 'deposit_account':");
    let results = TraversalEngine::execute(&store, &traversal_req, &BfsTraversalStrategy)?;
    for (edge, node) in &results {
        println!(
            "     - ({}) --[{}]--> ({})",
            edge.source, edge.edge_type, node.id
        );
    }

    println!("\n   Running Cycle Detection...");
    let cycles = detect_cycles(&store)?;
    if cycles.is_empty() {
        println!("     No cycles detected.");
    } else {
        println!("     Detected {} cycle(s):", cycles.len());
        for (i, cycle) in cycles.iter().enumerate() {
            let cycle_path = cycle
                .iter()
                .map(|n| n.0.clone())
                .collect::<Vec<_>>()
                .join(" -> ");
            println!("       Cycle #{}: {}", i + 1, cycle_path);
        }
    }

    println!("\n================================================================================");
    println!("Vertical Slice Integration Successful!");
    println!("================================================================================");

    Ok(())
}
