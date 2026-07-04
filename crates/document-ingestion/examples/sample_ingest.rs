use reliq_document_ingestion::{DocumentAdapter, LocalFilesAdapter};
use reliq_document_processing::chunk_document;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("=== RELIQ Document Ingestion & Processing Pipeline Demo ===");

    // Create a temporary workspace root and docs folder for the demonstration
    let temp_dir = std::env::temp_dir().join("reliq_demo_workspace");
    let docs_dir = temp_dir.join("docs");
    std::fs::create_dir_all(&docs_dir)?;

    // Write a sample requirement file
    let sample_file_path = docs_dir.join("atm_limit_rule.md");
    let sample_content = r#"---
title: ATM Daily Withdrawal Limit Rules
source_system: confluence
source_id: CONF-49122
author: sarah.architect@bank.com
---
# ATM Daily Withdrawal Limit Rules

This policy regulates the maximum daily cash withdrawal limits allowed at automated teller machines (ATMs).

## Business Rules

1. The default daily withdrawal limit for standard accounts is $500.
2. Platinum accounts are allowed an overdraft limit up to $2,000 upon manual verification.
3. Reject any withdrawal transactions where the customer age is under 18.
"#;
    std::fs::write(&sample_file_path, sample_content)?;
    println!("Created sample requirement file at: {:?}", sample_file_path);

    // Initialize LocalFilesAdapter
    let adapter = LocalFilesAdapter::new(temp_dir.clone(), docs_dir.clone());
    adapter.authenticate().await?;

    println!("Discovering documents in target directory...");
    let doc_paths = adapter.discover_documents().await?;
    println!("Discovered {} document(s).", doc_paths.len());

    for doc_path in doc_paths {
        println!("\nIngesting: {}", doc_path);
        let doc = adapter.fetch_document(&doc_path).await?;

        println!("  Document Title: {}", doc.title);
        println!("  Document ID: {}", doc.id);
        println!("  Source Type: {}", doc.source_type);
        println!(
            "  Metadata: {}",
            serde_json::to_string_pretty(&doc.metadata)?
        );
        println!("  Provenance System: {}", doc.provenance.source_system);
        println!("  Provenance Method: {}", doc.provenance.method);
        println!("  Checksum: {}", doc.provenance.checksum);

        println!("\nProcessing and chunking document (size = 20 words, overlap = 5 words)...");
        let chunks = chunk_document(&doc, 20, 5);
        println!("Generated {} chunk(s).", chunks.len());

        for (i, chunk) in chunks.iter().enumerate() {
            println!("  [Chunk {}]", i);
            println!("    Chunk ID: {}", chunk.id);
            println!("    Parent ID: {}", chunk.document_id);
            println!("    Index: {}", chunk.chunk_index);
            println!("    Raw Body (excerpt): {:?}", chunk.raw_body);
            println!("    Provenance Checksum: {}", chunk.provenance.checksum);
        }
    }

    // Clean up
    std::fs::remove_file(&sample_file_path)?;
    std::fs::remove_dir(&docs_dir)?;
    std::fs::remove_dir(&temp_dir)?;

    println!("\n=== Demo Completed Successfully ===");
    Ok(())
}
