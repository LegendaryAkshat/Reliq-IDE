use crate::{DependencyEdge, EstateEntity, EstateSnapshot};

/// Build canonical entity id (mirrors `estate_engine.models.entity_id`).
pub fn entity_id(kind: &str, name: &str) -> String {
    format!("{}:{}", kind.to_lowercase(), name.trim().to_uppercase())
}

pub fn dependencies_of<'a>(store: &'a EstateSnapshot, eid: &str) -> Vec<&'a DependencyEdge> {
    store.edges.iter().filter(|e| e.from_id == eid).collect()
}

pub fn dependents_of<'a>(store: &'a EstateSnapshot, eid: &str) -> Vec<&'a DependencyEdge> {
    store.edges.iter().filter(|e| e.to_id == eid).collect()
}

pub fn entities_by_kind<'a>(store: &'a EstateSnapshot, kind: &str) -> Vec<&'a EstateEntity> {
    store
        .entities
        .values()
        .filter(|e| e.kind == kind)
        .collect()
}

pub fn find_entity_by_name<'a>(store: &'a EstateSnapshot, name: &str) -> Option<&'a EstateEntity> {
    let upper = name.trim().to_uppercase();
    store.entities.values().find(|e| e.name.to_uppercase() == upper)
}

/// Resolve an estate entity by canonical id, then by name (preferring the requested kind).
pub fn resolve_entity<'a>(
    store: &'a EstateSnapshot,
    kind: &str,
    name: &str,
) -> Option<(&'a EstateEntity, String)> {
    let eid = entity_id(kind, name);
    if let Some(ent) = store.entities.get(&eid) {
        return Some((ent, eid));
    }
    let upper = name.trim().to_uppercase();
    if let Some(ent) = store
        .entities
        .values()
        .find(|e| e.name.to_uppercase() == upper && e.kind == kind)
    {
        return Some((ent, ent.id.clone()));
    }
    find_entity_by_name(store, name).map(|ent| (ent, ent.id.clone()))
}
