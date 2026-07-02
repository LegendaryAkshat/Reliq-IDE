//! Semantic IR generator — compresses graph neighborhoods into LLM-safe IR objects.

use std::fs;
use std::path::{Path, PathBuf};

use reliq_workspace::{dependencies_of, dependents_of, EstateSnapshot};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::scoring::simple_semantic_similarity;

fn ir_path(root: &Path) -> PathBuf {
    reliq_config::project_data_dir(root).join("semantic_ir.json")
}

pub fn make_ir_id(scope_type: &str, program: &str, name: &str) -> String {
    let raw = format!("{scope_type}:{program}:{name}").to_uppercase();
    let hash = Sha256::digest(raw.as_bytes());
    let hex: String = hash.iter().take(6).map(|b| format!("{b:02x}")).collect();
    format!("ir-{hex}")
}

fn parent_program<'a>(store: &'a EstateSnapshot, ent_id: &str) -> Option<&'a reliq_workspace::EstateEntity> {
    for edge in dependents_of(store, ent_id) {
        if let Some(parent) = store.entities.get(&edge.from_id) {
            if parent.kind == "program" {
                return Some(parent);
            }
        }
    }
    None
}

fn paragraph_fields(store: &EstateSnapshot, para_id: &str) -> Vec<String> {
    let mut names = Vec::new();
    for edge in dependencies_of(store, para_id) {
        if let Some(tgt) = store.entities.get(&edge.to_id) {
            if matches!(tgt.kind.as_str(), "variable" | "field" | "table") {
                names.push(tgt.name.clone());
            }
        }
    }
    names.truncate(12);
    names
}

fn rule_dependencies(store: &EstateSnapshot, rule_id: &str) -> Vec<String> {
    let mut deps = Vec::new();
    for edge in dependencies_of(store, rule_id) {
        if let Some(tgt) = store.entities.get(&edge.to_id) {
            deps.push(tgt.name.clone());
        }
    }
    deps.truncate(10);
    deps
}

fn semantic_ir_to_dict(
    ir_id: &str,
    scope_type: &str,
    scope_name: &str,
    program: &str,
    paragraph: &str,
    business_function: &str,
    inputs: &[String],
    outputs: &[String],
    logic_steps: &[String],
    constraints: &[String],
    dependencies: &[String],
    source_refs: &[Value],
    confidence: f64,
) -> Value {
    json!({
        "ir_id": ir_id,
        "scope": {
            "type": scope_type,
            "name": scope_name,
            "program": program,
            "paragraph": paragraph,
        },
        "business_function": business_function,
        "inputs": inputs,
        "outputs": outputs,
        "logic_steps": logic_steps,
        "constraints": constraints,
        "dependencies": dependencies,
        "evidence": source_refs,
        "confidence": confidence,
        "version": "1.0",
        "program": program,
    })
}

/// Build SemanticIR + SemanticChunk index from estate knowledge base and persist to disk.
pub fn build_semantic_ir_store(store: &EstateSnapshot, root: &Path) -> Value {
    let mut ir_objects: Vec<Value> = Vec::new();
    let mut chunks: Vec<Value> = Vec::new();

    for ent in store.entities.values() {
        if ent.kind == "business_rule" {
            let prog = ent
                .properties
                .get("program")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let para = ent
                .properties
                .get("paragraph")
                .and_then(|v| v.as_str())
                .unwrap_or(&ent.name)
                .to_string();
            let expr = ent
                .properties
                .get("expression")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let vars: Vec<String> = ent
                .properties
                .get("variables")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(String::from))
                        .collect()
                })
                .unwrap_or_default();
            let rule_type = ent
                .properties
                .get("rule_type")
                .and_then(|v| v.as_str())
                .unwrap_or("business_rule")
                .to_lowercase();
            let line = ent.properties.get("line").cloned();
            let file = ent.source_files.first().cloned().unwrap_or_default();
            let conf = ent
                .properties
                .get("confidence")
                .and_then(|v| v.as_f64())
                .unwrap_or(0.85);

            let constraints: Vec<String> = if expr.is_empty() {
                vec![]
            } else {
                vec![expr.to_string()]
            };
            ir_objects.push(semantic_ir_to_dict(
                &make_ir_id("business_rule", &prog, &ent.name),
                "business_rule",
                &ent.name,
                &prog,
                &para,
                &rule_type,
                &vars,
                &[],
                &[ent
                    .properties
                    .get("description")
                    .and_then(|v| v.as_str())
                    .unwrap_or(&ent.name)
                    .to_string()],
                &constraints,
                &rule_dependencies(store, &ent.id),
                &[json!({
                    "line": line,
                    "text": &expr[..expr.len().min(200)],
                    "file": file,
                })],
                conf,
            ));
        } else if ent.kind == "paragraph" {
            let prog_ent = parent_program(store, &ent.id);
            let prog_name = prog_ent
                .map(|p| p.name.clone())
                .unwrap_or_else(|| {
                    ent.properties
                        .get("program")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string()
                });
            let rules: Vec<_> = dependencies_of(store, &ent.id)
                .into_iter()
                .filter(|e| {
                    store
                        .entities
                        .get(&e.to_id)
                        .is_some_and(|t| t.kind == "business_rule")
                })
                .collect();
            let bf = if rules.iter().any(|r| {
                store.entities.get(&r.to_id).is_some_and(|t| {
                    t.properties
                        .get("rule_type")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .contains("THRESHOLD")
                })
            }) {
                "calculation"
            } else {
                "business_logic"
            };
            let deps: Vec<String> = dependencies_of(store, &ent.id)
                .iter()
                .filter_map(|e| store.entities.get(&e.to_id).map(|t| t.name.clone()))
                .take(8)
                .collect();
            let line = ent.properties.get("line").cloned();
            let file = ent.source_files.first().cloned().unwrap_or_default();
            let conf = if rules.is_empty() { 0.75 } else { 0.9 };

            ir_objects.push(semantic_ir_to_dict(
                &make_ir_id("paragraph", &prog_name, &ent.name),
                "paragraph",
                &ent.name,
                &prog_name,
                &ent.name,
                bf,
                &paragraph_fields(store, &ent.id),
                &[],
                &[format!("Execute paragraph {}", ent.name)],
                &[],
                &deps,
                &[json!({ "line": line, "file": file })],
                conf,
            ));
        }
    }

    for ent in store.entities.values() {
        if ent.kind == "program" {
            let is_entry = ent
                .properties
                .get("is_entry_point")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            chunks.push(json!({
                "chunk_id": format!("chunk:program:{}", ent.name),
                "chunk_type": "business_capability",
                "title": format!("Program {}", ent.name),
                "scope_nodes": [ent.id.clone()],
                "entry_nodes": if is_entry { vec![ent.id.clone()] } else { vec![] },
                "exit_nodes": [],
                "business_domain": ent.properties.get("program_type").and_then(|v| v.as_str()).unwrap_or("batch"),
                "confidence": if is_entry { 0.85 } else { 0.7 },
                "size_metrics": {
                    "dependencies": dependencies_of(store, &ent.id).len(),
                    "dependents": dependents_of(store, &ent.id).len(),
                },
            }));
        }
    }

    let payload = json!({
        "ir_objects": ir_objects,
        "chunks": chunks,
        "count": ir_objects.len(),
    });

    let path = ir_path(root);
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(&path, serde_json::to_string_pretty(&payload).unwrap_or_default());

    payload
}

pub fn load_semantic_ir_store(root: &Path) -> Value {
    let path = ir_path(root);
    if !path.is_file() {
        return json!({ "ir_objects": [], "chunks": [], "count": 0 });
    }
    fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| json!({ "ir_objects": [], "chunks": [], "count": 0 }))
}

pub fn ir_for_query(root: &Path, query: &str, limit: usize) -> Vec<Value> {
    let data = load_semantic_ir_store(root);
    let mut scored: Vec<(f64, Value)> = Vec::new();
    for ir in data["ir_objects"].as_array().unwrap_or(&vec![]) {
        let scope = ir.get("scope").cloned().unwrap_or(json!({}));
        let name = scope.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let text = format!(
            "{} {} {} {}",
            ir.get("business_function").and_then(|v| v.as_str()).unwrap_or(""),
            name,
            ir.get("logic_steps")
                .and_then(|v| v.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|v| v.as_str())
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .unwrap_or_default(),
            ir.get("inputs")
                .and_then(|v| v.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|v| v.as_str())
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .unwrap_or_default(),
        );
        let sim = simple_semantic_similarity(query, &text);
        let conf = ir.get("confidence").and_then(|v| v.as_f64()).unwrap_or(0.0);
        let score = sim * conf;
        if score > 0.05 {
            scored.push((score, ir.clone()));
        }
    }
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    scored.into_iter().take(limit).map(|(_, ir)| ir).collect()
}

/// Build semantic IR store (mirrors `ir_platform.semantic_ir.build_semantic_ir_store`).
pub fn build_semantic_ir(store: &EstateSnapshot, project_id: &str, root: &Path) -> Value {
    let payload = build_semantic_ir_store(store, root);
    let mut out = payload.as_object().cloned().unwrap_or_default();
    out.insert("project_id".into(), json!(project_id));
    out.insert("status".into(), json!("ready"));
    Value::Object(out)
}
