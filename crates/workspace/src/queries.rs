use std::collections::HashMap;

use serde_json::{Value, json};

use crate::{EstateEntity, EstateSnapshot, store};

/// Deterministic estate queries (mirrors `estate_engine.queries.EstateQueryEngine`).
pub struct EstateQueryEngine<'a> {
    store: &'a EstateSnapshot,
}

impl<'a> EstateQueryEngine<'a> {
    pub fn new(store: &'a EstateSnapshot) -> Self {
        Self { store }
    }

    pub fn total_lines(&self) -> usize {
        self.store.files.values().map(|f| f.line_count).sum()
    }

    pub fn count_entities(&self, kind: &str) -> usize {
        store::entities_by_kind(self.store, kind).len()
    }

    pub fn count_cics_screens(&self) -> usize {
        self.count_entities("cics_map") + self.count_entities("cics_resource")
    }

    pub fn entry_points(&self) -> Vec<String> {
        self.store
            .stats
            .get("entry_points")
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_else(|| {
                self.store
                    .files
                    .values()
                    .filter(|f| f.is_entry_point)
                    .map(|f| f.path.clone())
                    .collect()
            })
    }

    pub fn inventory_summary(&self) -> HashMap<String, Value> {
        let stats = &self.store.stats;
        let mut inv = HashMap::new();
        inv.insert("total_lines".to_string(), json!(self.total_lines()));
        inv.insert(
            "total_files_analyzed".to_string(),
            json!(self.store.files.len()),
        );
        inv.insert(
            "total_entities".to_string(),
            stats.get("entity_count").cloned().unwrap_or(json!(0)),
        );
        inv.insert(
            "total_dependencies".to_string(),
            stats.get("edge_count").cloned().unwrap_or(json!(0)),
        );
        inv.insert("tables".to_string(), json!(self.count_entities("table")));
        inv.insert(
            "copybooks".to_string(),
            json!(self.count_entities("copybook")),
        );
        inv.insert(
            "programs".to_string(),
            json!(self.count_entities("program")),
        );
        inv.insert(
            "jcl_jobs".to_string(),
            json!(self.count_entities("jcl_job")),
        );
        inv.insert(
            "entry_points".to_string(),
            stats.get("entry_point_count").cloned().unwrap_or(json!(0)),
        );
        inv.insert(
            "entities_by_kind".to_string(),
            stats.get("entities_by_kind").cloned().unwrap_or(json!({})),
        );
        inv
    }

    pub fn impact_of_entity(&self, kind: &str, name: &str) -> HashMap<String, Value> {
        let Some((entity, eid)) = store::resolve_entity(self.store, kind, name) else {
            return HashMap::from([
                ("entity".to_string(), json!(null)),
                ("dependencies".to_string(), json!([])),
                ("dependents".to_string(), json!([])),
                (
                    "summary".to_string(),
                    json!("Entity not found in estate index"),
                ),
            ]);
        };
        let inbound = store::dependents_of(self.store, &eid);
        let outbound = store::dependencies_of(self.store, &eid);

        let users: Vec<Value> = inbound
            .iter()
            .map(|edge| {
                let from_name = self
                    .store
                    .entities
                    .get(&edge.from_id)
                    .map(|e| e.name.clone())
                    .unwrap_or_else(|| edge.from_id.clone());
                let from_kind = self
                    .store
                    .entities
                    .get(&edge.from_id)
                    .map(|e| e.kind.clone())
                    .unwrap_or_default();
                json!({
                    "from_id": edge.from_id,
                    "from_name": from_name,
                    "from_kind": from_kind,
                    "rel_type": edge.rel_type,
                    "source_file": edge.source_file,
                    "line": edge.line,
                })
            })
            .collect();

        let uses: Vec<Value> = outbound
            .iter()
            .map(|edge| {
                let to_name = self
                    .store
                    .entities
                    .get(&edge.to_id)
                    .map(|e| e.name.clone())
                    .unwrap_or_else(|| edge.to_id.clone());
                let to_kind = self
                    .store
                    .entities
                    .get(&edge.to_id)
                    .map(|e| e.kind.clone())
                    .unwrap_or_default();
                json!({
                    "to_id": edge.to_id,
                    "to_name": to_name,
                    "to_kind": to_kind,
                    "rel_type": edge.rel_type,
                    "source_file": edge.source_file,
                    "line": edge.line,
                })
            })
            .collect();

        let summary = if users.is_empty() {
            format!("No dependents found for {kind} '{name}' in the knowledge base.")
        } else {
            format!("{} artifact(s) depend on {kind} '{name}'.", users.len())
        };

        let mut result = HashMap::new();
        result.insert("entity".to_string(), json!(entity.name));
        result.insert("kind".to_string(), json!(entity.kind));
        result.insert("exists_in_kb".to_string(), json!(true));
        result.insert("source_files".to_string(), json!(&entity.source_files));
        result.insert("direct_dependents".to_string(), json!(users.len()));
        result.insert("dependents".to_string(), json!(users));
        result.insert("direct_dependencies".to_string(), json!(uses.len()));
        result.insert("dependencies".to_string(), json!(uses));
        result.insert("summary".to_string(), json!(summary));
        result
    }

    pub fn entity_to_json(ent: &EstateEntity) -> Value {
        json!({
            "id": ent.id,
            "kind": ent.kind,
            "name": ent.name,
            "properties": ent.properties,
            "source_files": ent.source_files,
            "line_count": ent.line_count,
        })
    }
}
