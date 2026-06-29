use crate::{store, EstateSnapshot};

/// Pick the best entry program from the estate (mirrors `estate_engine.entry_program`).
pub fn pick_entry_program(store: &EstateSnapshot) -> Option<String> {
    let mut candidates: Vec<&crate::EstateEntity> = store
        .entities
        .values()
        .filter(|e| {
            e.kind == "program"
                && e.properties
                    .get("is_entry_point")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false)
        })
        .collect();

    if candidates.is_empty() {
        candidates = store::entities_by_kind(store, "program");
    }

    candidates.sort_by_key(|e| e.name.clone());
    candidates.first().map(|e| e.name.clone())
}
