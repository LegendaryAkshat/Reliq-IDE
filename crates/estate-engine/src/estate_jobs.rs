//! Background estate build jobs — mirrors `api/estate_jobs.py`.

use std::collections::HashMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;

use chrono::Utc;
use reliq_cache_db::{index_fingerprint, CacheDb};
use reliq_workspace::{create_service, EstateSnapshot, IndexResult};

use crate::analyzer::{load_or_build_estate, recompute_stats};

#[derive(Debug, Clone)]
pub struct EstateBuildJob {
    pub project_id: String,
    pub building: bool,
    pub force: bool,
    pub progress_pct: i32,
    pub current_file: String,
    pub started_at: String,
    pub finished_at: String,
    pub error: String,
    pub entity_count: usize,
    pub edge_count: usize,
}

static JOBS: OnceLock<Mutex<HashMap<String, Arc<Mutex<EstateBuildJob>>>>> = OnceLock::new();

fn jobs() -> &'static Mutex<HashMap<String, Arc<Mutex<EstateBuildJob>>>> {
    JOBS.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn get_build_job(project_id: &str) -> Option<EstateBuildJob> {
    let map = jobs().lock().ok()?;
    map.get(project_id)
        .and_then(|j| j.lock().ok())
        .map(|j| j.clone())
}

pub fn is_building(project_id: &str) -> bool {
    get_build_job(project_id).map(|j| j.building).unwrap_or(false)
}

/// Load estate from disk/SQLite without triggering a full rebuild.
pub fn load_store_from_disk(root: &Path, index: &IndexResult) -> Option<EstateSnapshot> {
    let db = CacheDb::new(root);
    let fp = index_fingerprint(index, None);
    if let Some(snap) = db.load_estate(Some(&fp)) {
        if !snap.entities.is_empty() {
            return Some(snap);
        }
    }
    let json_path = reliq_config::project_data_dir(root).join("estate_knowledge.json");
    if json_path.is_file() {
        if let Ok(content) = std::fs::read_to_string(&json_path) {
            if let Ok(snap) = serde_json::from_str::<EstateSnapshot>(&content) {
                if !snap.entities.is_empty() {
                    db.save_estate(&snap, &fp);
                    return Some(snap);
                }
            }
        }
    }
    None
}

pub fn start_estate_build(
    project_id: &str,
    root: &Path,
    index: IndexResult,
    force: bool,
    on_complete: impl FnOnce(EstateSnapshot) + Send + 'static,
) -> serde_json::Value {
    if let Ok(map) = jobs().lock() {
        if let Some(existing) = map.get(project_id) {
            if let Ok(job) = existing.lock() {
                if job.building {
                    return serde_json::json!({
                        "status": "already_running",
                        "building": true,
                        "progress_pct": job.progress_pct,
                        "current_file": job.current_file,
                    });
                }
            }
        }
    }

    let job = Arc::new(Mutex::new(EstateBuildJob {
        project_id: project_id.to_string(),
        building: true,
        force,
        progress_pct: 0,
        current_file: String::new(),
        started_at: Utc::now().to_rfc3339(),
        finished_at: String::new(),
        error: String::new(),
        entity_count: 0,
        edge_count: 0,
    }));

    if let Ok(mut map) = jobs().lock() {
        map.insert(project_id.to_string(), job.clone());
    }

    let root = root.to_path_buf();
    let pid = project_id.to_string();

    thread::spawn(move || {
        let job_ref = job.clone();
        let progress = Box::new(move |cur: usize, tot: usize, path: &str| {
            if let Ok(mut j) = job_ref.lock() {
                j.progress_pct = ((cur as f64 / tot.max(1) as f64) * 100.0) as i32;
                j.current_file = path.to_string();
            }
        });

        let partial_pid = pid.clone();
        let partial_job = job.clone();
        let partial = Box::new(move |snap: &EstateSnapshot| {
            let svc = create_service();
            let _ = svc.cache_estate(&partial_pid, snap.clone());
            if let Ok(mut j) = partial_job.lock() {
                j.entity_count = snap.entities.len();
                j.edge_count = snap.edges.len();
            }
        });

        let build_result = catch_unwind(AssertUnwindSafe(|| {
            load_or_build_estate(
                &root,
                &index,
                force,
                Some(progress),
                Some(partial),
            )
        }));

        match build_result {
            Ok(snap) => {
                let mut stats_snap = snap.clone();
                recompute_stats(&mut stats_snap);

                if let Ok(mut j) = job.lock() {
                    j.entity_count = stats_snap.entities.len();
                    j.edge_count = stats_snap.edges.len();
                    j.progress_pct = 100;
                    j.building = false;
                    j.finished_at = Utc::now().to_rfc3339();
                }
                on_complete(snap);
            }
            Err(_) => {
                if let Ok(mut j) = job.lock() {
                    j.building = false;
                    j.error = "Estate build failed unexpectedly".to_string();
                    j.finished_at = Utc::now().to_rfc3339();
                }
            }
        }
    });

    serde_json::json!({
        "status": "started",
        "building": true,
        "progress_pct": 0,
        "force": force,
    })
}
