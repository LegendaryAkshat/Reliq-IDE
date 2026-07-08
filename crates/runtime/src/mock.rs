use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::Path;

use chrono::{Duration, Utc};
use serde_json::{Value, json};

#[allow(dead_code)]
const STATUSES: &[&str] = &[
    "queued",
    "running",
    "output",
    "completed",
    "failed",
    "scheduled",
];

fn seeded_rng(name: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    name.hash(&mut hasher);
    hasher.finish()
}

fn pick_status(seed: u64) -> &'static str {
    let idx = (seed % 100) as usize;
    if idx < 72 {
        "completed"
    } else if idx < 78 {
        "failed"
    } else if idx < 84 {
        "running"
    } else if idx < 90 {
        "queued"
    } else if idx < 94 {
        "output"
    } else {
        "scheduled"
    }
}

fn fmt_duration(secs: u64) -> String {
    if secs >= 3600 {
        format!("{}h {}m", secs / 3600, (secs % 3600) / 60)
    } else if secs >= 60 {
        format!("{}m {}s", secs / 60, secs % 60)
    } else {
        format!("{secs}s")
    }
}

fn job_ai_insight(name: &str, status: &str, rc: u64) -> String {
    let upper = name.to_uppercase();
    let topic = if upper.contains("PAY") {
        "payroll batch"
    } else if upper.contains("CARD") || upper.starts_with("CB") {
        "card account processing"
    } else if upper.contains("CICS") {
        "CICS online transaction"
    } else if upper.contains("COMPILE") || upper.contains("COB") {
        "COBOL compile"
    } else {
        "batch workload"
    };

    match status {
        "failed" => {
            format!("RC {rc}: review {topic} JCL — check SYSOUT for abend in downstream step.")
        }
        "running" => format!("{topic} in flight — monitor elapsed time and spool DDs."),
        "queued" | "scheduled" => {
            format!("{topic} queued — confirm CLASS and MSGCLASS before peak window.")
        }
        "output" => format!("{topic} producing SYSOUT — verify DD allocations completed."),
        _ => format!("{topic} completed — estate links this JCL to dependent COBOL programs."),
    }
}

#[derive(Debug, Clone)]
pub struct MockRuntime;

impl MockRuntime {
    pub fn new() -> Self {
        Self
    }

    pub fn enrich_job(&self, job_entity: &Value, index: usize) -> Value {
        let default_name = format!("JOB{index:03}");
        let name = job_entity
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or(&default_name);
        let seed = seeded_rng(name);
        let status = pick_status(seed);
        let elapsed_sec = if matches!(status, "running" | "output" | "completed" | "failed") {
            12 + (seed % 7200)
        } else {
            0
        };
        let rc = if status == "failed" {
            [4u64, 8, 12, 16][(seed % 4) as usize]
        } else {
            0
        };

        let owners = ["PAYADM", "BATCH", "CICSUSR", "DEV01", "OPS"];
        let classes = ["A", "B", "C", "H"];
        let queues = ["BATCH", "NIGHT", "PAYROLL", "CICS"];
        let envs = ["DEV", "TEST", "PROD"];

        json!({
            "id": name,
            "name": name,
            "job_id": name,
            "kind": job_entity.get("kind").cloned().unwrap_or(json!("jcl_job")),
            "owner": owners[(seed % 5) as usize],
            "status": status,
            "class": classes[(seed % 4) as usize],
            "queue": queues[(seed % 4) as usize],
            "priority": (seed % 15) + 1,
            "elapsed_sec": elapsed_sec,
            "elapsed": fmt_duration(elapsed_sec),
            "return_code": rc,
            "progress": if status == "running" { 20 + (seed % 75) } else if matches!(status, "completed" | "failed") { 100 } else { 0 },
            "environment": envs[(seed % 3) as usize],
            "submitted": (Utc::now() - Duration::seconds((elapsed_sec + 60 + seed % 3600) as i64)).to_rfc3339(),
            "completed": if matches!(status, "completed" | "failed") { Some(Utc::now().to_rfc3339()) } else { None },
            "spool_count": (seed % 12) + 1,
            "source_files": job_entity.get("source_files").cloned().unwrap_or(json!([])),
            "ai_insight": job_ai_insight(name, status, rc),
            "programs_executed": 1 + (seed % 5),
            "datasets_touched": 2 + (seed % 8),
        })
    }

    pub fn pipeline_counts(&self, jobs: &[Value]) -> Value {
        let mut counts = json!({
            "queued": 0, "running": 0, "output": 0, "completed": 0, "archived": 0
        });
        for j in jobs {
            let st = j
                .get("status")
                .and_then(|v| v.as_str())
                .unwrap_or("completed");
            let key = if st == "scheduled" { "queued" } else { st };
            if let Some(obj) = counts.as_object_mut() {
                if let Some(v) = obj.get_mut(key) {
                    *v = json!(v.as_i64().unwrap_or(0) + 1);
                } else {
                    obj.insert(
                        "completed".to_string(),
                        json!(obj["completed"].as_i64().unwrap_or(0) + 1),
                    );
                }
            }
        }
        if let Some(obj) = counts.as_object_mut() {
            obj.insert(
                "archived".to_string(),
                json!((jobs.len() * 12 + 100)),
            );
        }
        counts
    }

    pub fn generate_spool(
        &self,
        job_name: &str,
        source_file: Option<&str>,
        root: Option<&Path>,
    ) -> Value {
        let mut jcl_content = String::new();
        if let (Some(sf), Some(r)) = (source_file, root) {
            let p = r.join(sf);
            if p.is_file()
                && let Ok(c) = std::fs::read_to_string(&p) {
                    jcl_content = c;
                }
        }
        if jcl_content.is_empty() {
            jcl_content = format!("//{job_name} JOB ...\n//STEP1 EXEC PGM=IEFBR14\n");
        }
        let full_text =
            format!("{jcl_content}\n*** JOB COMPLETED SUCCESSFUL ***\nRETURN CODE = 0\n");
        let lines: Vec<String> = full_text.lines().map(|l| l.to_string()).collect();
        json!({
            "job_id": job_name,
            "sections": [
                {"id": "jes", "title": "JES2 LOG", "lines": lines},
                {"id": "sysout", "title": "SYSOUT", "lines": []},
            ],
            "full_text": full_text
        })
    }

    pub fn rerun_job(&self, job_id: &str) -> Value {
        json!({
            "job_id": job_id,
            "new_job_id": format!("{job_id}R"),
            "status": "queued",
            "message": "Job resubmitted to mock runtime"
        })
    }

    pub fn list_connections(&self) -> Vec<Value> {
        vec![
            json!({"id": "hercules-local", "name": "Hercules TK5", "type": "mainframe", "host": "127.0.0.1", "port": 3270, "status": "available"}),
            json!({"id": "reliq-dev", "name": "Reliq DEV", "type": "mainframe", "status": "available"}),
            json!({"id": "reliq-test", "name": "Reliq TEST", "type": "mainframe", "status": "available"}),
        ]
    }

    pub fn connect(&self, connection_id: &str) -> Value {
        let message = if connection_id == "hercules-local" {
            "TN3270 and FTP session established on localhost"
        } else {
            "Connection profile activated"
        };
        json!({
            "id": connection_id,
            "status": "connected",
            "message": message,
            "last_tested": chrono::Utc::now().to_rfc3339(),
        })
    }

    pub fn dataset_permissions(&self, dataset_name: &str) -> Value {
        let seed = seeded_rng(dataset_name);
        let principals = ["BATCH", "CICSUSR", "PAYADM", "DEV01"];
        let accesses = ["READ/WRITE", "READ", "UPDATE"];
        json!({
            "dataset": dataset_name,
            "label": "Simulated ACL (dev)",
            "entries": [
                {"principal": principals[(seed % 4) as usize], "access": accesses[0]},
                {"principal": principals[((seed + 1) % 4) as usize], "access": accesses[1]},
            ]
        })
    }
}

impl Default for MockRuntime {
    fn default() -> Self {
        Self::new()
    }
}

impl crate::MainframeRuntime for MockRuntime {
    fn list_connections(&self) -> Vec<Value> {
        MockRuntime::list_connections(self)
    }

    fn connect(&self, connection_id: &str) -> Value {
        MockRuntime::connect(self, connection_id)
    }

    fn enrich_job(&self, job_entity: &Value, index: usize) -> Value {
        MockRuntime::enrich_job(self, job_entity, index)
    }

    fn pipeline_counts(&self, jobs: &[Value]) -> Value {
        MockRuntime::pipeline_counts(self, jobs)
    }

    fn generate_spool(
        &self,
        job_name: &str,
        source_file: Option<&str>,
        root: Option<&Path>,
    ) -> Value {
        MockRuntime::generate_spool(self, job_name, source_file, root)
    }

    fn rerun_job(&self, job_id: &str) -> Value {
        MockRuntime::rerun_job(self, job_id)
    }

    fn dataset_permissions(&self, dataset_name: &str) -> Value {
        MockRuntime::dataset_permissions(self, dataset_name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enrich_job_includes_ai_insight() {
        let rt = MockRuntime::new();
        let job = rt.enrich_job(&json!({"name": "PAYRUN042"}), 0);
        let insight = job.get("ai_insight").and_then(|v| v.as_str()).unwrap_or("");
        assert!(!insight.is_empty());
        assert!(!insight.contains("undefined"));
    }
}
