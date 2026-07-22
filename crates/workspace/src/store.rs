use crate::{DependencyEdge, EstateEntity, EstateSnapshot};

/// Build canonical entity id (mirrors `estate_engine.models.entity_id`).
pub fn entity_id(kind: &str, name: &str) -> String {
    format!("{}:{}", kind.to_lowercase(), name.trim().to_uppercase())
}

fn adjacency_available(store: &EstateSnapshot) -> bool {
    !store.adjacency_out.is_empty() || !store.adjacency_in.is_empty()
}

pub fn dependencies_of<'a>(store: &'a EstateSnapshot, eid: &str) -> Vec<&'a DependencyEdge> {
    if adjacency_available(store) {
        return store
            .adjacency_out
            .get(eid)
            .map(|idxs| {
                idxs.iter()
                    .filter_map(|&i| store.edges.get(i))
                    .collect()
            })
            .unwrap_or_default();
    }
    store.edges.iter().filter(|e| e.from_id == eid).collect()
}

pub fn dependents_of<'a>(store: &'a EstateSnapshot, eid: &str) -> Vec<&'a DependencyEdge> {
    if adjacency_available(store) {
        return store
            .adjacency_in
            .get(eid)
            .map(|idxs| {
                idxs.iter()
                    .filter_map(|&i| store.edges.get(i))
                    .collect()
            })
            .unwrap_or_default();
    }
    store.edges.iter().filter(|e| e.to_id == eid).collect()
}

pub fn entities_by_kind<'a>(store: &'a EstateSnapshot, kind: &str) -> Vec<&'a EstateEntity> {
    store.entities.values().filter(|e| e.kind == kind).collect()
}

pub fn find_entity_by_name<'a>(store: &'a EstateSnapshot, name: &str) -> Option<&'a EstateEntity> {
    let upper = name.trim().to_uppercase();
    store
        .entities
        .values()
        .find(|e| e.name.to_uppercase() == upper)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DependencyEdge, EstateSnapshot};
    use std::collections::HashMap;
    use std::path::Path;

    #[test]
    fn adjacency_speeds_neighbor_lookups() {
        let mut snap = EstateSnapshot::empty(Path::new("/tmp"));
        snap.edges.push(DependencyEdge {
            from_id: "program:A".into(),
            to_id: "program:B".into(),
            rel_type: "CALLS".into(),
            source_file: "a.cbl".into(),
            line: Some(10),
            properties: HashMap::new(),
            user_asserted: false,
        });
        snap.edges.push(DependencyEdge {
            from_id: "program:C".into(),
            to_id: "program:B".into(),
            rel_type: "CALLS".into(),
            source_file: "c.cbl".into(),
            line: Some(20),
            properties: HashMap::new(),
            user_asserted: false,
        });

        // Without adjacency: linear scan still works.
        assert_eq!(dependencies_of(&snap, "program:A").len(), 1);
        assert_eq!(dependents_of(&snap, "program:B").len(), 2);

        snap.rebuild_adjacency();
        assert_eq!(snap.adjacency_out["program:A"], vec![0]);
        assert_eq!(snap.adjacency_in["program:B"], vec![0, 1]);
        assert_eq!(dependencies_of(&snap, "program:A").len(), 1);
        assert_eq!(dependents_of(&snap, "program:B").len(), 2);
        assert!(dependencies_of(&snap, "program:missing").is_empty());
    }
}
