use std::collections::HashMap;

use chrono::Utc;
use serde_json::Value;
use uuid::Uuid;

use crate::{DependencyEdge, EstateEntity, EstateSnapshot, UserFeedback};

pub fn list_feedback(store: &EstateSnapshot) -> Vec<&UserFeedback> {
    store.feedback.iter().collect()
}

pub fn new_feedback(action: &str, payload: HashMap<String, Value>, note: &str) -> UserFeedback {
    UserFeedback {
        id: Uuid::new_v4().to_string(),
        action: action.to_string(),
        payload,
        created_at: Utc::now().to_rfc3339(),
        note: note.to_string(),
    }
}

fn upsert_entity(store: &mut EstateSnapshot, ent: EstateEntity) {
    store.entities.insert(ent.id.clone(), ent);
}

fn add_edge(store: &mut EstateSnapshot, edge: DependencyEdge) {
    store.edges.push(edge);
}

/// Apply user feedback to the estate store (mirrors `estate_engine.feedback.apply_feedback`).
pub fn apply_feedback(store: &mut EstateSnapshot, fb: &UserFeedback) -> HashMap<String, Value> {
    store.feedback.push(fb.clone());
    let action = fb.action.as_str();
    let payload = &fb.payload;

    match action {
        "add_entity" => {
            let id = payload
                .get("id")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let kind = payload
                .get("kind")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let name = payload
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let mut properties: HashMap<String, Value> = payload
                .get("properties")
                .and_then(|v| v.as_object())
                .map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
                .unwrap_or_default();
            properties.insert("user_asserted".into(), Value::Bool(true));
            let source_files: Vec<String> = payload
                .get("source_files")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(String::from))
                        .collect()
                })
                .unwrap_or_default();
            let ent = EstateEntity {
                id: id.clone(),
                kind,
                name,
                properties,
                source_files,
                line_count: 0,
            };
            upsert_entity(store, ent);
            HashMap::from([
                ("ok".into(), Value::Bool(true)),
                ("entity_id".into(), Value::String(id)),
            ])
        }
        "remove_entity" => {
            let eid = payload
                .get("id")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            store.entities.remove(&eid);
            store.edges.retain(|e| e.from_id != eid && e.to_id != eid);
            HashMap::from([
                ("ok".into(), Value::Bool(true)),
                ("removed".into(), Value::String(eid)),
            ])
        }
        "add_edge" | "assert_edge" => {
            let from_id = payload
                .get("from_id")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let to_id = payload
                .get("to_id")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let rel_type = payload
                .get("rel_type")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let source_file = payload
                .get("source_file")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let line = payload
                .get("line")
                .and_then(|v| v.as_u64())
                .map(|n| n as usize);
            let edge_props: HashMap<String, Value> = payload
                .get("properties")
                .and_then(|v| v.as_object())
                .map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
                .unwrap_or_default();
            let edge = DependencyEdge {
                from_id: from_id.clone(),
                to_id: to_id.clone(),
                rel_type: rel_type.clone(),
                source_file,
                line,
                properties: edge_props,
                user_asserted: true,
            };
            add_edge(store, edge);
            HashMap::from([
                ("ok".into(), Value::Bool(true)),
                ("edge".into(), json_edge(&from_id, &to_id, &rel_type)),
            ])
        }
        "remove_edge" => {
            let from_id = payload
                .get("from_id")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let to_id = payload.get("to_id").and_then(|v| v.as_str()).unwrap_or("");
            let rel_type = payload.get("rel_type").and_then(|v| v.as_str());
            let before = store.edges.len();
            store.edges.retain(|e| {
                if e.from_id != from_id || e.to_id != to_id {
                    return true;
                }
                if let Some(rt) = rel_type {
                    e.rel_type != rt
                } else {
                    false
                }
            });
            HashMap::from([
                ("ok".into(), Value::Bool(true)),
                (
                    "removed".into(),
                    Value::Number((before - store.edges.len()).into()),
                ),
            ])
        }
        "set_property" => {
            let eid = payload
                .get("id")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let key = payload
                .get("key")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let value = payload.get("value").cloned().unwrap_or(Value::Null);
            let Some(ent) = store.entities.get_mut(&eid) else {
                return HashMap::from([
                    ("ok".into(), Value::Bool(false)),
                    (
                        "error".into(),
                        Value::String(format!("Entity not found: {eid}")),
                    ),
                ]);
            };
            ent.properties.insert(key, value);
            ent.properties
                .insert("user_modified".into(), Value::Bool(true));
            HashMap::from([
                ("ok".into(), Value::Bool(true)),
                ("entity_id".into(), Value::String(eid)),
            ])
        }
        "annotate" | "sme_annotation" => {
            let eid = payload
                .get("id")
                .or_else(|| payload.get("entity_id"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let text = payload
                .get("text")
                .or_else(|| payload.get("annotation"))
                .and_then(|v| v.as_str())
                .unwrap_or(fb.note.as_str())
                .to_string();
            let author = payload
                .get("author")
                .and_then(|v| v.as_str())
                .unwrap_or("sme")
                .to_string();
            let Some(ent) = store.entities.get_mut(&eid) else {
                return HashMap::from([
                    ("ok".into(), Value::Bool(false)),
                    (
                        "error".into(),
                        Value::String(format!("Entity not found: {eid}")),
                    ),
                ]);
            };
            let mut annotations = ent
                .properties
                .get("sme_annotations")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();
            annotations.push(serde_json::json!({
                "id": fb.id,
                "text": text,
                "author": author,
                "created_at": fb.created_at,
            }));
            ent.properties
                .insert("sme_annotations".into(), Value::Array(annotations));
            ent.properties
                .insert("user_modified".into(), Value::Bool(true));
            HashMap::from([
                ("ok".into(), Value::Bool(true)),
                ("entity_id".into(), Value::String(eid)),
            ])
        }
        _ => HashMap::from([
            ("ok".into(), Value::Bool(false)),
            (
                "error".into(),
                Value::String(format!("Unknown action: {action}")),
            ),
        ]),
    }
}

fn json_edge(from_id: &str, to_id: &str, rel_type: &str) -> Value {
    serde_json::json!({
        "from_id": from_id,
        "to_id": to_id,
        "rel_type": rel_type,
    })
}
