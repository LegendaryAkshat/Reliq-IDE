use std::collections::HashMap;

use chrono::Utc;
use serde_json::Value;
use uuid::Uuid;

use crate::{UserFeedback, EstateSnapshot};

pub fn list_feedback(store: &EstateSnapshot) -> Vec<&UserFeedback> {
    store.feedback.iter().collect()
}

pub fn new_feedback(
    action: &str,
    payload: HashMap<String, Value>,
    note: &str,
) -> UserFeedback {
    UserFeedback {
        id: Uuid::new_v4().to_string(),
        action: action.to_string(),
        payload,
        created_at: Utc::now().to_rfc3339(),
        note: note.to_string(),
    }
}

/// Apply user feedback to the estate store (simplified mirror of `estate_engine.feedback`).
pub fn apply_feedback(store: &mut EstateSnapshot, fb: &UserFeedback) -> HashMap<String, Value> {
    let mut result = HashMap::new();
    match fb.action.as_str() {
        "assert_edge" => {
            if let (Some(from), Some(to), Some(rel)) = (
                fb.payload.get("from_id").and_then(|v| v.as_str()),
                fb.payload.get("to_id").and_then(|v| v.as_str()),
                fb.payload.get("rel_type").and_then(|v| v.as_str()),
            ) {
                store.edges.push(crate::DependencyEdge {
                    from_id: from.to_string(),
                    to_id: to.to_string(),
                    rel_type: rel.to_string(),
                    source_file: fb
                        .payload
                        .get("source_file")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    line: fb.payload.get("line").and_then(|v| v.as_u64()).map(|n| n as usize),
                    properties: HashMap::new(),
                    user_asserted: true,
                });
                result.insert("status".to_string(), Value::String("edge_added".to_string()));
            }
        }
        "remove_edge" => {
            if let (Some(from), Some(to)) = (
                fb.payload.get("from_id").and_then(|v| v.as_str()),
                fb.payload.get("to_id").and_then(|v| v.as_str()),
            ) {
                store.edges.retain(|e| !(e.from_id == from && e.to_id == to));
                result.insert("status".to_string(), Value::String("edge_removed".to_string()));
            }
        }
        _ => {
            result.insert(
                "status".to_string(),
                Value::String("recorded".to_string()),
            );
        }
    }
    store.feedback.push(fb.clone());
    result
}
