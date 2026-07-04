# ADR 0003: Asynchronous Ingestion Adapter Traits

## Status
Approved

## Context
Mainframe engineering document assets are spread across local file systems, version control logs, corporate Wikis (Confluence), issue trackers (Jira), and cloud storage (SharePoint). Connecting to these sources requires network calls that are inherently high-latency and subject to throttling or socket timeouts.

## Decision
We define the core `DocumentAdapter` trait in `crates/document-ingestion/src/adapter.rs` using native Rust 2024 async traits. All discovery, authentication, fetching, and synchronization operations are `async` by default, leveraging the Tokio runtime.

## Consequences
- **Concurrency**: Multiple ingestion adapters can run concurrently on tokio thread pools.
- **Future-Proofing**: We can add Confluence, Jira, webhooks, and REST sync endpoints without blocking Tauri UI threads or backend execution.
- **Error Propagation**: Uses `anyhow::Result` to support clean error logging for failed network requests.
