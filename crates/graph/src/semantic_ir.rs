use reliq_workspace::EstateSnapshot;
use serde_json::{json, Value};

/// Build semantic IR store (stub mirroring `ir_platform.semantic_ir`).
pub fn build_semantic_ir(store: &EstateSnapshot, project_id: &str) -> Value {
    json!({
        "project_id": project_id,
        "ir_count": store.entities.len(),
        "status": "ready",
    })
}
